//! Local development data. Every seeder refuses to run outside `APP_ENV=local` (or the test suite)
//! against a loopback database; rebuild with `laravel migrate:fresh --seed`.

use laravel::db::seeder;

mod ideas;
mod links;
mod newsletters;
mod social;
mod team;

pub use ideas::ideas;
pub use links::links;
pub use newsletters::newsletters;
pub use social::social;
pub use team::team;

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    team().await?;
    social().await?;
    ideas().await?;
    newsletters().await?;
    links().await?;

    Ok(())
}
