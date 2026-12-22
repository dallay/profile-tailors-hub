use laravel::db;

#[laravel::input]
#[validate(authenticated)]
pub(crate) struct Input {
    default_domain_id: Option<uuid::Uuid>,
}

pub(crate) async fn default_domain_id(workspace: uuid::Uuid) -> laravel::Result<Option<uuid::Uuid>> {
    db::table("link_workspace_preferences")
        .filter(laravel::db::col("workspace_id").eq(workspace))
        .value::<uuid::Uuid>("default_domain_id")
        .await
}

pub(crate) async fn save(workspace: uuid::Uuid, user: uuid::Uuid, input: Input) -> laravel::Result<()> {
    laravel::db::transaction(async move |tx| {
        let row = tx
            .query("SELECT m.role FROM workspaces w JOIN workspace_memberships m ON m.workspace_id=w.id WHERE w.id=$1 AND w.archived_at IS NULL AND m.user_id=$2 FOR UPDATE OF w,m")
            .bind(workspace)
            .bind(user)
            .select_one()
            .await?
            .ok_or_else(|| laravel::abort(404))?;
        if row.try_get::<String>("role")? != "owner" {
            return Err(laravel::abort(403));
        }
        if let Some(domain) = input.default_domain_id {
            tx.query("SELECT id FROM link_domains WHERE id=$1 AND workspace_id=$2 AND status='verified'")
                .bind(domain)
                .bind(workspace)
                .select_one()
                .await?
                .ok_or_else(|| laravel::abort(404))?;
        }
        tx.query(
            "INSERT INTO link_workspace_preferences(workspace_id,default_domain_id,updated_at)
             VALUES($1,$2,$3) ON CONFLICT(workspace_id) DO UPDATE
             SET default_domain_id=excluded.default_domain_id,updated_at=excluded.updated_at",
        )
        .bind(workspace)
        .bind(input.default_domain_id)
        .bind(laravel::now().timestamp().as_second())
        .statement()
        .await?;
        Ok(())
    })
    .await
}
