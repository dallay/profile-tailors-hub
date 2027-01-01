use laravel::db::seeder;

#[seeder]
pub async fn newsletters() -> laravel::Result<()> {
    super::team().await?;
    let _team = super::team::find().await?;

    Ok(())
}
