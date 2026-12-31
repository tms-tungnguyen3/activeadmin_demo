//! Public holidays, and whether a leave is paid.

use sea_orm_migration::prelude::*;

use crate::spec::{add, create};

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, m: &SchemaManager) -> Result<(), DbErr> {
        create(m, "holidays", &["day:d!", "name:s"]).await?;
        add(m, "leave_requests", "kind:s=annual").await
    }

    async fn down(&self, m: &SchemaManager) -> Result<(), DbErr> {
        m.drop_table(Table::drop().table(Alias::new("holidays")).take())
            .await?;
        m.alter_table(
            Table::alter()
                .table(Alias::new("leave_requests"))
                .drop_column(Alias::new("kind"))
                .take(),
        )
        .await
    }
}
