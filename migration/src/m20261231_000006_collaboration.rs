//! Comments, saved views, edit locks and the notification inbox.

use sea_orm_migration::prelude::*;

use crate::spec::create;

#[derive(DeriveMigrationName)]
pub struct Migration;

const TABLES: &[(&str, &[&str])] = &[
    (
        "admin_comments",
        &[
            "tenant_key:s",
            "resource:s",
            "record_id:s",
            "user_pid:s",
            "body:t",
        ],
    ),
    (
        "admin_views",
        &[
            "resource:s",
            "name:s",
            "owner_pid:s",
            "shared:f",
            "query:t",
            "columns:j?",
        ],
    ),
    (
        "admin_locks",
        &["resource:s", "record_id:s", "owner_pid:s", "expires_at:at"],
    ),
    (
        "admin_notifications",
        &[
            "recipient_pid:s",
            "title:s",
            "body:t?",
            "level:s",
            "resource:s?",
            "record_id:s?",
            "expires_at:at",
            "read_at:at?",
        ],
    ),
];

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, m: &SchemaManager) -> Result<(), DbErr> {
        for (table, columns) in TABLES {
            create(m, table, columns).await?;
        }
        // The entities read 64-bit ids.
        for (table, _) in TABLES {
            m.get_connection()
                .execute_unprepared(&format!("ALTER TABLE {table} ALTER COLUMN id TYPE bigint"))
                .await?;
        }
        // One holder per record.
        m.create_index(
            Index::create()
                .name("idx-admin_locks-resource-record_id")
                .table(Alias::new("admin_locks"))
                .col(Alias::new("resource"))
                .col(Alias::new("record_id"))
                .unique()
                .to_owned(),
        )
        .await
    }

    async fn down(&self, m: &SchemaManager) -> Result<(), DbErr> {
        for (table, _) in TABLES {
            m.drop_table(Table::drop().table(Alias::new(*table)).take())
                .await?;
        }
        Ok(())
    }
}
