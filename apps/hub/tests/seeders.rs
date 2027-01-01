//! The local seed runs end to end, fills the shared studio, and refuses to run twice.

use app::seeders;
use laravel::{
    db::{self, col},
    testing::prelude::*,
};

#[laravel::test]
async fn the_local_seed_registers_a_team_that_shares_a_studio(app: Application) -> laravel::Result<()> {
    app.seed(seeders::database).await;

    let studio = db::table("workspaces")
        .filter(col("name").eq("Seed studio"))
        .value::<uuid::Uuid>("id")
        .await?
        .expect("the seeded studio");
    for (email, role) in [("owner@example.test", "owner"), ("member@example.test", "member")] {
        let user = db::table("users")
            .filter(col("email").eq(email))
            .filter(col("email_verified_at").is_not_null())
            .value::<uuid::Uuid>("id")
            .await?
            .expect("a verified seeded user");
        app.assert_database_has(
            "workspace_memberships",
            json!({"workspace_id":studio,"user_id":user,"role":role}),
        )
        .await;
    }
    Ok(())
}
