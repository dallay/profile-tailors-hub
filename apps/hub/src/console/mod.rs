mod demo;
mod inspire;

use laravel::schedule::{self, Schedule};

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule.command("inspire").hourly();
    schedule.command("outbox:dispatch").every_minute();
    schedule.command("publishing:dispatch").every_minute();
    schedule
        .command("publishing:refresh-profiles")
        .hourly()
        .without_overlapping();
    schedule
        .command("newsletters:dispatch")
        .every_minute()
        .without_overlapping();
    schedule.command("workflow:recover").every_minute();
    schedule
        .command("newsletters:reconcile")
        .every_minute()
        .without_overlapping();
    schedule.command("workspaces:purge-expired").hourly();
    schedule.command("newsletters:purge-expired-imports").hourly();
    schedule
        .command("ideas:refresh-feeds")
        .every_five_minutes()
        .without_overlapping();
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

#[laravel::console::command("newsletters:recover-outbox")]
async fn recover_newsletter_outbox(console: &mut laravel::console::Console) -> laravel::Result<()> {
    let recovered = crate::newsletters::recover_outbox_events().await?;
    console.info(format!("Recovered {recovered} newsletter outbox event(s)."));
    Ok(())
}

#[laravel::console::command("publishing:dispatch")]
async fn dispatch_publications() -> laravel::Result<()> {
    crate::publishing::worker::dispatch_due().await
}

/// Reads again the name and picture of the channel accounts whose turn it is.
#[laravel::console::command("publishing:refresh-profiles")]
async fn refresh_profiles(console: &mut laravel::console::Console) -> laravel::Result<()> {
    let updated = crate::publishing::profiles::refresh_due().await?;
    console.info(format!("Refreshed {updated} channel account profile(s)."));
    Ok(())
}

/// Reads the content garden's feeds whose turn has come.
#[laravel::console::command("ideas:refresh-feeds")]
async fn refresh_feeds(console: &mut laravel::console::Console) -> laravel::Result<()> {
    let read = crate::ideas::feeds::refresh_due().await?;
    console.info(format!("Read {read} feed(s)."));
    Ok(())
}

#[laravel::console::command("workspaces:purge-expired")]
async fn purge_expired_workspaces(console: &mut laravel::console::Console) -> laravel::Result<()> {
    let count = crate::workspaces::laravel_adapter::purge_expired().await?;
    console.info(format!("Purged {count} expired workspace(s)."));
    Ok(())
}

#[laravel::console::command("platform:grant-admin")]
async fn grant_platform_admin(console: &mut laravel::console::Console) -> laravel::Result<u8> {
    let email = console
        .ask("Verified account email")
        .required(true)
        .await?
        .trim()
        .to_ascii_lowercase();
    let granted = laravel::db::transaction(async move |tx| {
        let Some(row) = tx.query("SELECT id FROM users WHERE lower(email)=$1 AND email_verified_at IS NOT NULL FOR UPDATE").bind(email).select_one().await? else { return Ok(false) };
        let id:uuid::Uuid=row.try_get("id")?;
        let created=tx.query("INSERT INTO platform_administrators(user_id) VALUES($1) ON CONFLICT DO NOTHING RETURNING user_id").bind(id).select_one().await?;
        if created.is_some() {
            tx.query("INSERT INTO platform_audit(actor_id,action,subject_id,occurred_at) VALUES(NULL,'administrator.granted',$1,$2)").bind(id).bind(laravel::now().timestamp().as_second()).statement().await?;
        }
        Ok(true)
    }).await?;
    if granted {
        console.success("Platform administrator granted or already present.");
        Ok(0)
    } else {
        console.error("Verified account not found.");
        Ok(1)
    }
}

#[laravel::console::command("newsletters:dispatch")]
async fn dispatch_newsletters() -> laravel::Result<()> {
    crate::newsletters::infrastructure::dispatch_monitored().await
}

#[laravel::console::command("newsletters:reconcile")]
async fn reconcile_newsletters() -> laravel::Result<()> {
    crate::newsletters::infrastructure::reconcile().await
}

#[laravel::console::command("newsletters:purge-expired-imports")]
async fn purge_expired_newsletter_imports(console: &mut laravel::console::Console) -> laravel::Result<()> {
    let count = crate::newsletters::imports::purge_expired().await?;
    console.info(format!("Purged {count} expired subscriber import payload(s)."));
    Ok(())
}
