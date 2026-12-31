//! What a public demo does for itself: data and accounts on start, and both put
//! back every few hours. Nothing here runs unless `DEMO_RESET_HOURS` is set,
//! except filling an empty database.

use loco_rs::prelude::*;
use sea_orm::{ColumnTrait, ConnectionTrait, EntityTrait, PaginatorTrait, QueryFilter};

use crate::models::_entities::{orders, users};
use crate::tasks::{daily::Daily, seed_demo::SeedDemo};

/// The demo's accounts: the admin, staff and a viewer.
pub const ACCOUNTS: [&str; 3] = [
    "admin@example.com",
    "staff@example.com",
    "viewer@example.com",
];

/// The password of all three, from `DEMO_PASSWORD`.
pub fn password() -> String {
    std::env::var("DEMO_PASSWORD").unwrap_or_else(|_| "demo1234".into())
}

/// How often to put the data back, from `DEMO_RESET_HOURS`. Unset or 0: never,
/// and then this is not a public demo.
pub fn reset_hours() -> Option<u64> {
    let hours = std::env::var("DEMO_RESET_HOURS").ok()?;
    hours.parse().ok().filter(|hours| *hours > 0)
}

/// A free host sleeps before a timer fires and keeps no files, so a demo also
/// starts afresh each time it wakes.
pub async fn on_boot(ctx: &AppContext) -> Result<()> {
    if reset_hours().is_some() {
        reset(ctx).await
    } else if orders::Entity::find().count(&ctx.db).await? == 0 {
        fill(ctx).await
    } else {
        Ok(())
    }
}

/// Throws away what visitors changed.
pub async fn reset(ctx: &AppContext) -> Result<()> {
    ctx.db
        .execute_unprepared(
            "DO $$ DECLARE names text; BEGIN
               SELECT string_agg(format('%I', tablename), ', ') INTO names
                 FROM pg_tables
                WHERE schemaname = current_schema()
                  AND tablename NOT IN ('users', 'seaql_migrations');
               EXECUTE 'TRUNCATE ' || names || ' RESTART IDENTITY CASCADE';
             END $$",
        )
        .await?;
    // Anyone may register; only the demo's own accounts stay.
    users::Entity::delete_many()
        .filter(users::Column::Email.is_not_in(ACCOUNTS))
        .exec(&ctx.db)
        .await?;
    fill(ctx).await
}

async fn fill(ctx: &AppContext) -> Result<()> {
    let vars = task::Vars::from_cli_args(vec![("password".into(), password())]);
    SeedDemo.run(ctx, &vars).await?;
    Daily.run(ctx, &task::Vars::default()).await
}
