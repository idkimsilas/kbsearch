pub mod entities;
pub mod migration;

use sea_orm::{Database, DatabaseConnection, DbErr};
use sea_orm_migration::prelude::*;

pub struct Migrator;

#[async_trait::async_trait]
impl MigratorTrait for Migrator {
    fn migrations() -> Vec<Box<dyn MigrationTrait>> {
        vec![Box::new(migration::Migration)]
    }
}

pub async fn connect_database(db_path: &str) -> Result<DatabaseConnection, DbErr> {
    Database::connect(format!("sqlite:{}", db_path)).await
}
