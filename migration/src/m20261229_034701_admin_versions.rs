use loco_rs::schema::*;
use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, m: &SchemaManager) -> Result<(), DbErr> {
        create_table(
            m,
            "admin_versions",
            &[
                ("id", ColType::PkAuto),
                ("resource", ColType::String),
                ("record_id", ColType::String),
                ("user_pid", ColType::String),
                ("snapshot", ColType::Json),
            ],
            &[],
        )
        .await
    }

    async fn down(&self, m: &SchemaManager) -> Result<(), DbErr> {
        drop_table(m, "admin_versions").await
    }
}
