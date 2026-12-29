use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, m: &SchemaManager) -> Result<(), DbErr> {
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
        m.drop_index(
            Index::drop()
                .name("idx-admin_locks-resource-record_id")
                .table(Alias::new("admin_locks"))
                .to_owned(),
        )
        .await
    }
}
