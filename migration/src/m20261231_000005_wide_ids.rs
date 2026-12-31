//! Postgres makes `integer` 32 bits; the entities read every id as 64.

use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, m: &SchemaManager) -> Result<(), DbErr> {
        m.get_connection()
            .execute_unprepared(
                "DO $$ DECLARE c record; BEGIN
                   FOR c IN SELECT table_name, column_name FROM information_schema.columns
                            WHERE table_schema = current_schema() AND data_type = 'integer'
                              AND table_name <> 'seaql_migrations'
                   LOOP
                     EXECUTE format('ALTER TABLE %I ALTER COLUMN %I TYPE bigint',
                                    c.table_name, c.column_name);
                   END LOOP;
                 END $$",
            )
            .await?;
        Ok(())
    }

    async fn down(&self, _m: &SchemaManager) -> Result<(), DbErr> {
        Ok(())
    }
}
