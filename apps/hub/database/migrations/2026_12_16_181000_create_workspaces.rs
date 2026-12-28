use laravel::db::{Transaction, col};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("workspaces", |table| {
            table.id();
            table.string("name").length(120);
            // A unique identity link makes default provisioning idempotent.
            table
                .foreign_id("personal_user_id")
                .nullable()
                .references("users")
                .cascade_on_delete();
            table.unique(["personal_user_id"]);
            table.big_integer("archived_at").nullable().index();
            table
                .foreign_id("archived_by")
                .nullable()
                .references("users")
                .null_on_delete();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("workspace_memberships", |table| {
            table.id();
            table.foreign_id("workspace_id").constrained().cascade_on_delete();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.string("role").length(16);
            table.timestamps();
            table.unique(["workspace_id", "user_id"]);
            table.index(["user_id", "workspace_id"]);
            table.check("workspace_member_role", col("role").is_in(["owner", "member"]));
        })
        .await?;
    tx.schema()
        .create("workspace_invitations", |table| {
            table.id();
            table.foreign_id("workspace_id").constrained().cascade_on_delete();
            table.string("email").length(254);
            table.string("digest").length(64).unique();
            table.big_integer("expires_at");
            table.string("state").length(16);
            table.index(["workspace_id", "state"]);
            table.check(
                "workspace_invitation_state",
                col("state").is_in(["pending", "accepted", "revoked"]),
            );
        })
        .await
}
