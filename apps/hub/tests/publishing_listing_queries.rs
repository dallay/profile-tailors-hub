//! The Social page runs the same number of statements however many posts a workspace holds:
//! each read is one bounded query, never one per post. Kept in its own test binary because the
//! query listener sees every connection in the process.

mod support;

use app::models::User;
use laravel::{db, testing::prelude::*};
use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering},
};
use support::create_workspace;

async fn seed(workspace: uuid::Uuid, author: uuid::Uuid, count: i64) -> laravel::Result<()> {
    db::transaction(async move |tx| {
        tx.query(
            "INSERT INTO posts(workspace_id,user_id,request_key,body,network,visibility,created_by)
             SELECT $1,$2,'q'||g,'Post '||g,'linkedin','workspace',$2 FROM generate_series(1,$3) g",
        )
        .bind(workspace)
        .bind(author)
        .bind(count)
        .statement()
        .await?;
        tx.query(
            "INSERT INTO publications(post_id,state,due_at,zone)
             SELECT id,'scheduled',2000000000+(row_number() OVER (ORDER BY id))::bigint*60,'UTC'
             FROM posts WHERE workspace_id=$1",
        )
        .bind(workspace)
        .statement()
        .await?;
        Ok(())
    })
    .await
}

#[laravel::test]
async fn every_view_runs_a_fixed_number_of_statements(app: Application) -> laravel::Result<()> {
    let statements = Arc::new(AtomicUsize::new(0));
    let counter = statements.clone();
    db::listen(move |_| {
        counter.fetch_add(1, Ordering::SeqCst);
    });
    let owner = User::factory().create().await?;
    let small = create_workspace(&app, &owner, "Few").await?;
    let large = create_workspace(&app, &owner, "Many").await?;
    seed(small, owner.id, 3).await?;
    seed(large, owner.id, 400).await?;

    let views = [
        "view=list",
        "view=queue",
        "view=attention",
        "view=month&from=1999990000&to=2003000000&zone=UTC",
    ];
    for view in views {
        let mut counts = Vec::new();
        for workspace in [small, large] {
            statements.store(0, Ordering::SeqCst);
            app.get(format!("/w/{workspace}/publishing?network=linkedin&{view}"))
                .acting_as(&owner)
                .await
                .assert_ok();
            counts.push(statements.load(Ordering::SeqCst));
        }
        assert_eq!(
            counts[0], counts[1],
            "{view}: 3 posts and 400 posts run the same statements"
        );
        println!("{view}: {} statements", counts[0]);
    }
    Ok(())
}
