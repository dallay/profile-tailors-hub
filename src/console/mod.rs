mod demo;
mod inspire;

use laravel::schedule::{self, Schedule};

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule.command("inspire").hourly();
    schedule.command("outbox:dispatch").every_minute();
    schedule.command("publishing:dispatch").every_minute();
    schedule.command("workspaces:purge-expired").hourly();
}

mod identity;

#[laravel::console::command("outbox:dispatch")]
async fn dispatch_outbox() -> laravel::Result<()> {
    let connection = laravel::db::default_connection()?;
    for _ in 0..100 {
        if !crate::outbox::dispatch_one(&connection, crate::listeners::workspace_activity::apply).await? {
            break;
        }
    }
    Ok(())
}

#[laravel::console::command("publishing:dispatch")]
async fn dispatch_publications() -> laravel::Result<()> {
    crate::publishing::worker::dispatch_due().await
}

#[laravel::console::command("workspaces:purge-expired")]
async fn purge_expired_workspaces(console: &mut laravel::console::Console) -> laravel::Result<()> {
    let count = crate::workspaces::laravel_adapter::purge_expired().await?;
    console.info(format!("Purged {count} expired workspace(s)."));
    Ok(())
}
