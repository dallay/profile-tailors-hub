//! Step 5b-2 of `docs/architecture/social-ownership-and-accounts.md`: only an account's connector
//! consents to sharing it. An owner's consent shares it at once; a member's waits for an owner,
//! who approves or rejects it. Approval shares the account as it is then, with publishing by
//! members off, as for any newly shared account.

use super::{
    access::{self, Access, Action, Row, Visibility},
    accounts::{self, Lock},
    application::Author,
    now,
};
use laravel::db::{self, Transaction};
use serde::Serialize;

#[laravel::input]
#[validate(authenticated)]
pub(crate) struct Verdict {
    pub approve: bool,
}

/// What consenting to share did.
#[derive(Debug, Serialize)]
pub(crate) struct Asked {
    /// The waiting request, for a member; none when an owner shared at once.
    pub id: Option<uuid::Uuid>,
    /// `shared` or `pending`.
    pub status: &'static str,
}

/// A request as its requester and owners see it. The account is named because its connector asked
/// to share it; its credential never is.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Listed {
    id: uuid::Uuid,
    account: Option<uuid::Uuid>,
    provider: Option<String>,
    display_name: Option<String>,
    requester: String,
    mine: bool,
    status: String,
    requested_at: i64,
    decided_at: Option<i64>,
    can_decide: bool,
    can_withdraw: bool,
}

/// A request is seen by its requester and by owners; anyone else gets 404.
fn shown(requester: uuid::Uuid) -> Row {
    Row {
        author: requester,
        visibility: Visibility::Workspace,
    }
}

/// The connector consents to share their private account. An owner's consent shares it now; a
/// member's opens a request, and asking again while it waits returns that request.
pub(crate) async fn ask(
    tx: &mut Transaction<'_>,
    access: Access,
    workspace: uuid::Uuid,
    id: uuid::Uuid,
) -> laravel::Result<Asked> {
    let account = accounts::find(tx, workspace, id, Lock::Update)
        .await?
        .ok_or_else(|| laravel::abort(404))?;
    access.row(Action::ShareAccount, account.grant.row())?;
    // `ShareAccount` holds only for the connector, so they are the one acting here.
    let connector = account.grant.connector;
    if access.is_owner() {
        // A request they made while still a member is answered by this share; a 409 below rolls
        // the answer back with it.
        tx.query(
            "UPDATE social_account_share_requests SET status='approved',decided_by=$2,decided_at=$3
              WHERE account_id=$1 AND status='pending'",
        )
        .bind(id)
        .bind(connector)
        .bind(now())
        .statement()
        .await?;
        accounts::share(tx, workspace, &account, connector).await?;
        return Ok(Asked {
            id: None,
            status: "shared",
        });
    }
    let waiting = tx
        .query("SELECT id FROM social_account_share_requests WHERE account_id=$1 AND status='pending'")
        .bind(id)
        .scalar::<uuid::Uuid>()
        .await?;
    let request = match waiting {
        Some(request) => request,
        None => tx
            .query(
                "INSERT INTO social_account_share_requests(workspace_id,account_id,requested_by,requested_at)
                 VALUES ($1,$2,$3,$4) RETURNING id",
            )
            .bind(workspace)
            .bind(id)
            .bind(connector)
            .bind(now())
            .scalar::<uuid::Uuid>()
            .await?
            .ok_or_else(|| laravel::Error::msg("share request insert returned no id"))?,
    };
    Ok(Asked {
        id: Some(request),
        status: "pending",
    })
}

/// Bounds the share request history rendered in Preferences; newest rows come first.
const MAX_LISTED_REQUESTS: i64 = 100;

/// The requests the reader may see: every one for an owner, their own for a member.
pub(crate) async fn list_in_tx(
    tx: &mut Transaction<'_>,
    access: Access,
    actor: Author,
) -> laravel::Result<Vec<Listed>> {
    let rows = tx
        .query(
            "SELECT r.id,r.account_id,a.provider,a.display_name,u.name,r.requested_by,r.status,
                    r.requested_at,r.decided_at
               FROM social_account_share_requests r
               JOIN users u ON u.id=r.requested_by
               LEFT JOIN social_accounts a ON a.id=r.account_id
              WHERE r.workspace_id=$1 AND (r.requested_by=$2 OR $3)
              ORDER BY r.requested_at DESC, r.id DESC
              LIMIT $4",
        )
        .bind(actor.workspace)
        .bind(actor.user)
        .bind(access.is_owner())
        .bind(MAX_LISTED_REQUESTS)
        .select()
        .await?;
    rows.iter()
        .map(|row| {
            let requester: uuid::Uuid = row.try_get("requested_by")?;
            let status: String = row.try_get("status")?;
            let pending = status == "pending";
            Ok(Listed {
                id: row.try_get("id")?,
                account: row.try_get("account_id")?,
                provider: row.try_get("provider")?,
                display_name: row.try_get("display_name")?,
                requester: row.try_get("name")?,
                mine: requester == actor.user,
                can_decide: pending && access.allows(Action::DecideAccountShare, shown(requester)),
                can_withdraw: pending && access.allows(Action::WithdrawAccountShare, shown(requester)),
                status,
                requested_at: row.try_get("requested_at")?,
                decided_at: row.try_get("decided_at")?,
            })
        })
        .collect()
}

pub(crate) async fn list(actor: Author) -> laravel::Result<Vec<Listed>> {
    db::transaction(async move |tx| {
        let access = access::authorize_read(tx, actor).await?;
        list_in_tx(tx, access, actor).await
    })
    .await
}

/// A waiting request of the workspace, locked, with the action checked against its requester.
async fn waiting(
    tx: &mut Transaction<'_>,
    access: Access,
    workspace: uuid::Uuid,
    id: uuid::Uuid,
    action: Action,
) -> laravel::Result<(uuid::Uuid, Option<uuid::Uuid>)> {
    let row = tx
        .query(
            "SELECT requested_by,account_id,status FROM social_account_share_requests
              WHERE id=$1 AND workspace_id=$2 FOR UPDATE",
        )
        .bind(id)
        .bind(workspace)
        .select_one()
        .await?
        .ok_or_else(|| laravel::abort(404))?;
    let requester: uuid::Uuid = row.try_get("requested_by")?;
    if !access.sees_request(requester) {
        return Err(laravel::abort(404));
    }
    access.row(action, shown(requester))?;
    if row.try_get::<String>("status")? != "pending" {
        return Err(laravel::abort(409));
    }
    Ok((requester, row.try_get("account_id")?))
}

async fn close(tx: &mut Transaction<'_>, id: uuid::Uuid, status: &str, by: uuid::Uuid) -> laravel::Result<()> {
    tx.query("UPDATE social_account_share_requests SET status=$2,decided_by=$3,decided_at=$4 WHERE id=$1")
        .bind(id)
        .bind(status)
        .bind(by)
        .bind(now())
        .statement()
        .await?;
    Ok(())
}

/// An owner approves or rejects a member's waiting request. Approval checks the account again:
/// it must still be the requester's private account, or the request stays open and answers 409.
pub(crate) async fn decide(actor: Author, id: uuid::Uuid, verdict: Verdict) -> laravel::Result<&'static str> {
    db::transaction(async move |tx| {
        let access = access::authorize(tx, actor, Action::View).await?;
        let (requester, account) = waiting(tx, access, actor.workspace, id, Action::DecideAccountShare).await?;
        if !verdict.approve {
            close(tx, id, "rejected", actor.user).await?;
            return Ok("rejected");
        }
        let account = match account {
            Some(account) => accounts::find(tx, actor.workspace, account, Lock::Update).await?,
            None => None,
        };
        let account = account.ok_or_else(|| laravel::abort(409))?;
        if account.grant.connector != requester || account.grant.visibility != Visibility::Private {
            return Err(laravel::abort(409));
        }
        accounts::share(tx, actor.workspace, &account, actor.user).await?;
        close(tx, id, "approved", actor.user).await?;
        Ok("approved")
    })
    .await
}

/// The requester takes back their consent while the request still waits.
pub(crate) async fn withdraw(actor: Author, id: uuid::Uuid) -> laravel::Result<()> {
    db::transaction(async move |tx| {
        let access = access::authorize(tx, actor, Action::View).await?;
        waiting(tx, access, actor.workspace, id, Action::WithdrawAccountShare).await?;
        close(tx, id, "withdrawn", actor.user).await
    })
    .await
}
