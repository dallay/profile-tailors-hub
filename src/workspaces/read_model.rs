//! Tenant-scoped dashboard queries, separate from workspace mutations.

use laravel::db::{self, FromRow, col};
use serde::Serialize;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Overview {
    member_count: u64,
    pending_invites: Option<u64>,
    recent_activity: Vec<Activity>,
}

#[derive(FromRow, Serialize)]
#[serde(rename_all = "camelCase")]
struct Activity {
    event_id: u64,
    action: String,
    occurred_at: i64,
}

pub(crate) async fn overview(workspace_id: u64, actor: u64) -> laravel::Result<Option<Overview>> {
    db::transaction(async move |_| {
        // Workspace mutations acquire the same row lock first. Authorization and tenant
        // reads cannot straddle a concurrent membership removal, archive or deletion.
        let visible = db::table("workspaces")
            .filter(col("id").eq(workspace_id))
            .filter(col("archived_at").is_null())
            .lock_for_update()
            .value::<u64>("id")
            .await?;
        if visible.is_none() {
            return Ok(None);
        }

        let members = db::table("workspace_memberships").filter(col("workspace_id").eq(workspace_id));
        let role = members
            .clone()
            .filter(col("user_id").eq(actor))
            .value::<String>("role")
            .await?;
        let pending_invites = match role.as_deref() {
            Some("owner") => Some(
                db::table("workspace_invitations")
                    .filter(col("workspace_id").eq(workspace_id))
                    .filter(col("state").eq("pending"))
                    .filter(col("expires_at").gt(laravel::now().timestamp().as_second()))
                    .count()
                    .await?,
            ),
            Some("member") => None,
            _ => return Ok(None),
        };

        Ok(Some(Overview {
            member_count: members.count().await?,
            pending_invites,
            recent_activity: db::table("workspace_activity")
                .filter(col("workspace_id").eq(workspace_id))
                .order_by(col("event_id").desc())
                .limit(12)
                .get::<Activity>()
                .await?,
        }))
    })
    .await
}
