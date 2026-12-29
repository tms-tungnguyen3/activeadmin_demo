//! The front page: figures, charts and the latest orders.

use activeadmin::{ActiveAdmin, Card, CardRow, ChartSeries, Context, MetricFormat, Tone};
use sea_orm::{ConnectionTrait, DbBackend, FromQueryResult, Statement};
use serde_json::json;

#[derive(FromQueryResult)]
struct Point {
    label: String,
    value: f64,
}

/// Run a query returning `label` and `value` columns.
async fn points(ctx: &Context, sql: &str) -> Result<Vec<(String, f64)>, String> {
    let statement = Statement::from_string(DbBackend::Postgres, sql);
    let rows = ctx.db.query_all_raw(statement).await.map_err(|e| e.to_string())?;
    rows.iter()
        .map(|row| {
            Point::from_query_result(row, "")
                .map(|p| (p.label, p.value))
                .map_err(|e| e.to_string())
        })
        .collect()
}

async fn figure(ctx: Context, sql: &str) -> Result<f64, String> {
    Ok(points(&ctx, sql).await?.first().map_or(0.0, |p| p.1))
}

const REVENUE: &str = "SELECT '' AS label, COALESCE(SUM(total_cents),0)::float8 / 100 AS value FROM orders
    WHERE stage <> 'cancelled' AND placed_at > now() - interval '30 days'";
const REVENUE_BEFORE: &str = "SELECT '' AS label, COALESCE(SUM(total_cents),0)::float8 / 100 AS value FROM orders
    WHERE stage <> 'cancelled' AND placed_at <= now() - interval '30 days' AND placed_at > now() - interval '60 days'";
const ORDERS: &str = "SELECT '' AS label, COUNT(*)::float8 AS value FROM orders WHERE placed_at > now() - interval '30 days'";
const ORDERS_BEFORE: &str = "SELECT '' AS label, COUNT(*)::float8 AS value FROM orders
    WHERE placed_at <= now() - interval '30 days' AND placed_at > now() - interval '60 days'";
const CUSTOMERS: &str = "SELECT '' AS label, COUNT(*)::float8 AS value FROM customers";
const LOW_STOCK: &str = "SELECT '' AS label, COUNT(*)::float8 AS value FROM products WHERE stock < 10 AND deleted_at IS NULL";
const MONTHLY: &str = "SELECT to_char(month, 'Mon') AS label, COALESCE(SUM(o.total_cents),0)::float8 / 100 AS value
    FROM generate_series(date_trunc('month', now()) - interval '5 months', date_trunc('month', now()), '1 month') month
    LEFT JOIN orders o ON date_trunc('month', o.placed_at) = month AND o.stage <> 'cancelled'
    GROUP BY month ORDER BY month";
const BY_STAGE: &str = "SELECT initcap(stage) AS label, COUNT(*)::float8 AS value FROM orders GROUP BY stage ORDER BY 2 DESC";
const BY_CATEGORY: &str = "SELECT c.name AS label, SUM(i.quantity)::float8 AS value FROM order_items i
    JOIN products p ON p.id = i.product_id JOIN categories c ON c.id = p.category_id
    GROUP BY c.name ORDER BY 2 DESC LIMIT 6";

#[derive(FromQueryResult)]
struct Latest {
    id: i32,
    code: String,
    customer: String,
    total: String,
    stage: String,
}

pub fn register(admin: ActiveAdmin) -> ActiveAdmin {
    let by_stage = ["new", "packing", "shipped", "delivered", "cancelled"]
        .iter()
        .fold(
            Card::donut("by_stage", "Orders by stage", |ctx| async move { points(&ctx, BY_STAGE).await }),
            |card, stage| {
                let tone = super::sales::stage_tone(stage);
                let mut label = stage.to_string();
                label[..1].make_ascii_uppercase();
                card.color(&label, if *stage == "shipped" { Tone::Neutral } else { tone })
            },
        );
    admin
        .card(
            Card::value("revenue", "Revenue, last 30 days", |ctx| figure(ctx, REVENUE))
                .prefix("$")
                .format(MetricFormat::Decimal { digits: 0 })
                .trend(|ctx| figure(ctx, REVENUE_BEFORE)),
        )
        .card(Card::value("orders", "Orders, last 30 days", |ctx| figure(ctx, ORDERS)).trend(|ctx| figure(ctx, ORDERS_BEFORE)))
        .card(Card::value("customers", "Customers", |ctx| figure(ctx, CUSTOMERS)))
        .card(Card::value("low_stock", "Low on stock", |ctx| figure(ctx, LOW_STOCK)))
        .card(
            Card::area("monthly", "Revenue by month", |ctx| async move {
                Ok(vec![ChartSeries::new("Revenue", points(&ctx, MONTHLY).await?)])
            })
            .size(3, 4),
        )
        .card(by_stage.size(1, 4))
        .card(
            Card::column("by_category", "Units sold by category", |ctx| async move {
                Ok(vec![ChartSeries::new("Units", points(&ctx, BY_CATEGORY).await?)])
            })
            .size(2, 4),
        )
        .card(
            Card::table(
                "latest",
                "Latest orders",
                &[("code", "Order"), ("customer", "Customer"), ("total", "Total"), ("stage", "Stage")],
                |ctx| async move {
                    let sql = "SELECT o.id, o.code, c.name AS customer, '$' || to_char(o.total_cents / 100.0, 'FM999,990.00') AS total,
                        initcap(o.stage) AS stage FROM orders o JOIN customers c ON c.id = o.customer_id
                        ORDER BY o.placed_at DESC LIMIT 7";
                    let statement = Statement::from_string(DbBackend::Postgres, sql);
                    let rows = ctx.db.query_all_raw(statement).await.map_err(|e| e.to_string())?;
                    rows.iter()
                        .map(|row| {
                            let o = Latest::from_query_result(row, "").map_err(|e| e.to_string())?;
                            let cells = [json!(o.code), json!(o.customer), json!(o.total), json!(o.stage)];
                            Ok(CardRow::new(cells).record(i64::from(o.id)))
                        })
                        .collect()
                },
            )
            .row_links("orders")
            .size(2, 4),
        )
}
