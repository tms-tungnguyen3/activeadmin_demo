use loco_rs::schema::*;
use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, m: &SchemaManager) -> Result<(), DbErr> {
        create_table(
            m,
            "admin_views",
            &[
                ("id", ColType::PkAuto),
                ("resource", ColType::String),
                ("name", ColType::String),
                ("owner_pid", ColType::String),
                ("shared", ColType::Boolean),
                ("query", ColType::Text),
                ("columns", ColType::JsonNull),
            ],
            &[],
        )
        .await
    }

    async fn down(&self, m: &SchemaManager) -> Result<(), DbErr> {
        drop_table(m, "admin_views").await
    }
}
