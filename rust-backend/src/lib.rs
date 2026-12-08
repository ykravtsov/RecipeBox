mod controllers;
mod error;
mod scrape;
mod migration;
pub mod models;
mod routes;
mod services;
mod views;

pub use error::AppError;
pub use routes::build_router;

pub async fn connect_and_migrate(
    database_url: &str,
) -> Result<sea_orm::DatabaseConnection, AppError> {
    use sea_orm_migration::MigratorTrait;
    let db = sea_orm::Database::connect(database_url).await?;
    migration::Migrator::up(&db, None).await?;
    Ok(db)
}

pub async fn seed_test_user(db: &sea_orm::DatabaseConnection) -> Result<(), AppError> {
    services::auth::seed_test_user(db).await
}
