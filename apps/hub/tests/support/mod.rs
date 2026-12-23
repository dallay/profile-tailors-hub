//! Helpers shared by the Social publishing feature tests.

use app::models::User;
use laravel::{
    db::{self, col},
    testing::prelude::*,
};

/// Creates a team workspace owned by `owner` and returns its id.
pub async fn create_workspace(app: &Application, owner: &User, name: &str) -> laravel::Result<uuid::Uuid> {
    app.post("/workspaces")
        .acting_as(owner)
        .json(json!({"name":name}))
        .await
        .assert_ok();
    Ok(db::table("workspaces")
        .filter(col("name").eq(name))
        .value::<uuid::Uuid>("id")
        .await?
        .expect("created workspace"))
}
