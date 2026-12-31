//! Money owed back to a subscription, and how much of a purchase line arrived.

use sea_orm_migration::prelude::*;

use crate::spec::add;

#[derive(DeriveMigrationName)]
pub struct Migration;

const ADDED: &[(&str, &str, &str)] = &[
    ("subscriptions", "credit", "credit:i"),
    ("purchase_order_items", "received", "received:i"),
];

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, m: &SchemaManager) -> Result<(), DbErr> {
        for (table, _, spec) in ADDED {
            add(m, table, spec).await?;
        }
        Ok(())
    }

    async fn down(&self, m: &SchemaManager) -> Result<(), DbErr> {
        for (table, column, _) in ADDED {
            m.alter_table(
                Table::alter()
                    .table(Alias::new(*table))
                    .drop_column(Alias::new(*column))
                    .take(),
            )
            .await?;
        }
        Ok(())
    }
}
