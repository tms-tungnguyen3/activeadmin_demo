use loco_rs::schema::*;
use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, m: &SchemaManager) -> Result<(), DbErr> {
        create_table(
            m,
            "admin_changes",
            &[
                ("id", ColType::PkAuto),
                ("subject_table", ColType::String),
                ("subject_id", ColType::String),
                ("action", ColType::String),
                ("user_pid", ColType::String),
                ("changes", ColType::JsonNull),
            ],
            &[],
        )
        .await
    }

    async fn down(&self, m: &SchemaManager) -> Result<(), DbErr> {
        drop_table(m, "admin_changes").await
    }
}
