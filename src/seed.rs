//! What a public demo does for itself: data and accounts on start, and both put
//! back every few hours. Nothing here runs unless `DEMO_RESET_HOURS` is set,
//! except filling an empty database.

use chrono::{Duration, Utc};
use loco_rs::prelude::*;
use sea_orm::{
    sea_query::{Alias, Expr, ExprTrait, Order, Query},
    ColumnTrait, ConnectionTrait, EntityTrait, PaginatorTrait, QueryFilter,
};

use crate::admin::kit;
use crate::models::_entities::{admin_comments, orders, users as accounts};
use crate::models::users;
use crate::tasks::{daily::Daily, seed_demo::SeedDemo, seed_history::SeedHistory};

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

/// The script that fills in the admin's sign-in, for a public demo only.
pub fn prefill() -> Option<String> {
    reset_hours()?;
    let login = serde_json::json!({ "email": ACCOUNTS[0], "password": password() });
    Some(format!(
        "window.demoLogin = {login};\n{}",
        include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/admin/prefill.js"
        ))
    ))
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
    accounts::Entity::delete_many()
        .filter(accounts::Column::Email.is_not_in(ACCOUNTS))
        .exec(&ctx.db)
        .await?;
    fill(ctx).await
}

async fn fill(ctx: &AppContext) -> Result<()> {
    let vars = task::Vars::from_cli_args(vec![("password".into(), password())]);
    SeedDemo.run(ctx, &vars).await?;
    Daily.run(ctx, &task::Vars::default()).await?;
    SeedHistory.run(ctx, &task::Vars::default()).await?;
    conversation(ctx).await
}

/// A few notices and remarks, so the bell and the record pages have something
/// to show.
async fn conversation(ctx: &AppContext) -> Result<()> {
    let admin = users::Model::find_by_email(&ctx.db, ACCOUNTS[0]).await?;
    let staff = users::Model::find_by_email(&ctx.db, ACCOUNTS[1]).await?;
    let said = |error: String| Error::string(&error);
    if admin_comments::Entity::find().count(&ctx.db).await? > 0 {
        return Ok(());
    }
    let month = Utc::now().fixed_offset() + Duration::days(30);
    for (resource, status, title) in [
        ("leave_requests", "pending", "A leave request is waiting"),
        (
            "purchase_orders",
            "submitted",
            "A purchase order is waiting for approval",
        ),
        ("posts", "pending_review", "A post is waiting for review"),
        ("orders", "pending", "A new order to confirm"),
    ] {
        let Some(id) = first(ctx, resource, status).await? else {
            continue;
        };
        kit::insert(
            &ctx.db,
            "admin_notifications",
            vec![
                ("recipient_pid", admin.pid.to_string().into()),
                ("title", title.into()),
                ("level", "info".into()),
                ("resource", resource.into()),
                ("record_id", id.to_string().into()),
                ("expires_at", month.into()),
            ],
        )
        .await
        .map_err(said)?;
        for (who, body) in [
            (&staff, "Could you take a look at this one?"),
            (&admin, "Will do this afternoon."),
        ] {
            kit::insert(
                &ctx.db,
                "admin_comments",
                vec![
                    ("tenant_key", "".into()),
                    ("resource", resource.into()),
                    ("record_id", id.to_string().into()),
                    ("user_pid", who.pid.to_string().into()),
                    ("body", body.into()),
                ],
            )
            .await
            .map_err(said)?;
        }
    }
    Ok(())
}

/// The newest record of `table` in `status`.
async fn first(ctx: &AppContext, table: &str, status: &str) -> Result<Option<i64>> {
    let mut statement = Query::select();
    statement
        .column(Alias::new("id"))
        .from(Alias::new(table))
        .and_where(Expr::col(Alias::new("status")).eq(status))
        .order_by(Alias::new("id"), Order::Desc)
        .limit(1);
    let row = ctx.db.query_one(&statement).await?;
    Ok(row.and_then(|row| row.try_get("", "id").ok()))
}
