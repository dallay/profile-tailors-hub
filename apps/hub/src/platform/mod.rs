use laravel::{
    db::{self, FromRow, Transaction},
    validation::Validate,
};
use serde::Serialize;

#[derive(Validate)]
struct Email {
    #[validate(required, email, max_length(254))]
    email: String,
}

#[laravel::input]
#[validate(anyone)]
pub(crate) struct Signup {
    email: String,
    locale: Option<String>,
    consent: Consent,
}
#[derive(serde::Deserialize, Validate)]
pub(crate) struct Consent {
    #[serde(rename = "earlyAccess")]
    early_access: bool,
    marketing: bool,
}

pub(crate) async fn join(input: Signup) -> laravel::Result<()> {
    let email = input.email.trim().to_ascii_lowercase();
    if (Email { email: email.clone() }).validate().await.is_err() || !input.consent.early_access {
        return Err(laravel::abort(422));
    }
    let locale = input.locale.as_deref().unwrap_or("en");
    if !matches!(locale, "en" | "es") {
        return Err(laravel::abort(422));
    }
    let locale = locale.to_owned();
    db::transaction(async move |tx|{
        // A repeated signup never silently changes an existing request.
        tx.query("INSERT INTO waitlist_entries(email,locale,marketing_requested,requested_at,request_version) VALUES($1,$2,$3,$4,'1') ON CONFLICT(email) DO NOTHING")
            .bind(email).bind(locale).bind(input.consent.marketing).bind(laravel::now().timestamp().as_second()).statement().await?;
        Ok(())
    }).await
}

pub(crate) async fn require_admin(tx: &mut Transaction<'_>, user: uuid::Uuid) -> laravel::Result<()> {
    tx.query("SELECT user_id FROM platform_administrators WHERE user_id=$1 FOR UPDATE")
        .bind(user)
        .select_one()
        .await?
        .ok_or_else(|| laravel::abort(403))?;
    Ok(())
}

#[derive(FromRow, Serialize)]
pub(crate) struct WaitlistEntry {
    id: uuid::Uuid,
    email: String,
    locale: String,
    marketing_requested: bool,
    requested_at: i64,
    status: String,
}
#[derive(FromRow, Serialize)]
pub(crate) struct Account {
    id: uuid::Uuid,
    name: String,
    email: String,
    verified: bool,
    admin: bool,
}
#[derive(FromRow, Serialize)]
pub(crate) struct Audit {
    id: uuid::Uuid,
    actor_id: Option<uuid::Uuid>,
    action: String,
    subject_id: Option<uuid::Uuid>,
    occurred_at: i64,
}

pub(crate) async fn dashboard(user: uuid::Uuid) -> laravel::Result<(Vec<WaitlistEntry>, Vec<Account>, Vec<Audit>)> {
    db::transaction(async move |tx| {
        require_admin(tx,user).await?;
        let waitlist=tx.query("SELECT id,email,locale,marketing_requested,requested_at,status FROM waitlist_entries ORDER BY id DESC LIMIT 200").select_as().await?;
        let accounts=tx.query("SELECT u.id,u.name,u.email,(u.email_verified_at IS NOT NULL) AS verified,EXISTS(SELECT FROM platform_administrators a WHERE a.user_id=u.id) AS admin FROM users u ORDER BY u.id DESC LIMIT 200").select_as().await?;
        let audit=tx.query("SELECT id,actor_id,action,subject_id,occurred_at FROM platform_audit ORDER BY id DESC LIMIT 200").select_as().await?;
        Ok((waitlist,accounts,audit))
    }).await
}

pub(crate) async fn change(user: uuid::Uuid, id: uuid::Uuid, action: &str) -> laravel::Result<()> {
    let action = action.to_owned();
    db::transaction(async move |tx| {
        require_admin(tx, user).await?;
        let row = match action.as_str() {
            "invited" => {
                tx.query("UPDATE waitlist_entries SET status='invited' WHERE id=$1 RETURNING id")
                    .bind(id)
                    .select_one()
                    .await?
            }
            "waiting" => {
                tx.query("UPDATE waitlist_entries SET status='waiting' WHERE id=$1 RETURNING id")
                    .bind(id)
                    .select_one()
                    .await?
            }
            "delete" => {
                tx.query("DELETE FROM waitlist_entries WHERE id=$1 RETURNING id")
                    .bind(id)
                    .select_one()
                    .await?
            }
            _ => return Err(laravel::abort(422)),
        };
        row.ok_or_else(|| laravel::abort(404))?;
        tx.query("INSERT INTO platform_audit(actor_id,action,subject_id,occurred_at) VALUES($1,$2,$3,$4)")
            .bind(user)
            .bind(format!("waitlist.{action}"))
            .bind(id)
            .bind(laravel::now().timestamp().as_second())
            .statement()
            .await?;
        Ok(())
    })
    .await
}
