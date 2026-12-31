use std::collections::BTreeMap;

use activeadmin::{ActiveAdmin, Card, CardRow, ChartSeries, Context, MetricFormat};
use chrono::{Duration, Utc};
use sea_orm::{ColumnTrait, EntityTrait, PaginatorTrait, QueryFilter, QueryOrder, QuerySelect};
use serde_json::json;

use crate::models::_entities::{customers, order_items, orders, product_variants, products};

/// Fewer than this many left is low stock.
pub const LOW_STOCK: i64 = 5;

/// The statuses that count as a sale.
const SOLD: [&str; 4] = ["confirmed", "processing", "shipped", "delivered"];

/// The period the figures and charts cover.
const DAYS: i64 = 30;

/// The orders that count as sales (confirmed and not cancelled), in the
/// period that ended `periods_ago` periods back.
async fn sales(ctx: &Context, periods_ago: i64) -> Result<Vec<orders::Model>, String> {
    let until = Utc::now() - Duration::days(DAYS * periods_ago);
    orders::Entity::find()
        .filter(orders::Column::Status.is_in(SOLD))
        .filter(orders::Column::OrderedAt.gt(until - Duration::days(DAYS)))
        .filter(orders::Column::OrderedAt.lte(until))
        .all(&ctx.db)
        .await
        .map_err(|e| e.to_string())
}

async fn revenue(ctx: Context, periods_ago: i64) -> Result<f64, String> {
    let sales = sales(&ctx, periods_ago).await?;
    Ok(sales.iter().map(|o| o.total).sum::<i64>() as f64)
}

async fn count(ctx: Context, periods_ago: i64) -> Result<f64, String> {
    Ok(sales(&ctx, periods_ago).await?.len() as f64)
}

async fn average(ctx: Context, periods_ago: i64) -> Result<f64, String> {
    let sales = sales(&ctx, periods_ago).await?;
    let total: i64 = sales.iter().map(|o| o.total).sum();
    Ok((total / sales.len().max(1) as i64) as f64)
}

pub fn cards(panel: ActiveAdmin) -> ActiveAdmin {
    panel
        .card(
            Card::dashboard_value("range_revenue", "Revenue in range", |card| async move {
                let days: i64 = card.range.and_then(|r| r.parse().ok()).unwrap_or(7);
                let since = Utc::now() - Duration::days(days);
                let rows = orders::Entity::find()
                    .filter(orders::Column::Status.is_in(SOLD))
                    .filter(orders::Column::OrderedAt.gt(since))
                    .all(&card.app.db)
                    .await
                    .map_err(|e| e.to_string())?;
                Ok(rows.iter().map(|o| o.total).sum::<i64>())
            })
            .ranges(&[("7", "7 days"), ("30", "30 days"), ("90", "90 days")])
            .format(MetricFormat::Compact)
            .suffix(" ₫"),
        )
        .card(
            Card::value("all_revenue", "Total revenue", |ctx| async move {
                let rows = orders::Entity::find()
                    .filter(orders::Column::Status.is_in(SOLD))
                    .all(&ctx.db)
                    .await
                    .map_err(|e| e.to_string())?;
                Ok(rows.iter().map(|o| o.total).sum::<i64>())
            })
            .format(MetricFormat::Compact)
            .suffix(" ₫"),
        )
        .card(crate::admin::kit::count_card(
            "all_orders",
            "Total orders",
            "orders",
            None,
        ))
        .card(Card::column(
            "by_month",
            "Revenue by month",
            |ctx| async move {
                let mut months = BTreeMap::new();
                for order in orders::Entity::find()
                    .filter(orders::Column::Status.is_in(SOLD))
                    .all(&ctx.db)
                    .await
                    .map_err(|e| e.to_string())?
                {
                    let month = order.ordered_at.format("%Y-%m").to_string();
                    *months.entry(month).or_insert(0.0) += order.total as f64;
                }
                Ok(vec![ChartSeries::new(
                    "Revenue",
                    months.into_iter().collect(),
                )])
            },
        ))
        .card(
            Card::value("revenue", "Revenue, 30 days", |ctx| revenue(ctx, 0))
                .trend(|ctx| revenue(ctx, 1))
                .format(MetricFormat::Compact)
                .suffix(" ₫"),
        )
        .card(
            Card::value("orders", "Sales, 30 days", |ctx| count(ctx, 0)).trend(|ctx| count(ctx, 1)),
        )
        .card(
            Card::value("average", "Average order value", |ctx| average(ctx, 0))
                .trend(|ctx| average(ctx, 1))
                .format(MetricFormat::Compact)
                .suffix(" ₫"),
        )
        .card(Card::value("pending", "Pending orders", |ctx| async move {
            let count = orders::Entity::find()
                .filter(orders::Column::Status.eq("pending"))
                .count(&ctx.db)
                .await;
            count.map_err(|e| e.to_string())
        }))
        .card(Card::value(
            "low_stock",
            "Low stock variants",
            |ctx| async move {
                let count = product_variants::Entity::find()
                    .filter(product_variants::Column::Stock.lt(LOW_STOCK))
                    .count(&ctx.db)
                    .await;
                count.map_err(|e| e.to_string())
            },
        ))
        .card(Card::area(
            "revenue_by_day",
            "Revenue by day",
            |ctx| async move {
                // Every day of the period, so a quiet one shows as zero.
                let mut days: BTreeMap<String, f64> = (0..DAYS)
                    .map(|ago| {
                        (Utc::now() - Duration::days(ago))
                            .format("%m-%d")
                            .to_string()
                    })
                    .map(|day| (day, 0.0))
                    .collect();
                for order in sales(&ctx, 0).await? {
                    let day = order.ordered_at.format("%m-%d").to_string();
                    if let Some(total) = days.get_mut(&day) {
                        *total += order.total as f64;
                    }
                }
                Ok(vec![ChartSeries::new(
                    "Revenue",
                    days.into_iter().collect(),
                )])
            },
        ))
        .card(Card::donut(
            "by_status",
            "Orders by status",
            |ctx| async move {
                let mut statuses = BTreeMap::new();
                for order in orders::Entity::find()
                    .all(&ctx.db)
                    .await
                    .map_err(|e| e.to_string())?
                {
                    *statuses.entry(order.status).or_insert(0.0) += 1.0;
                }
                Ok(statuses.into_iter().collect())
            },
        ))
        .card(Card::bars(
            "best_sellers",
            "Best-selling products",
            |ctx| async move {
                let sold: Vec<i64> = sales(&ctx, 0).await?.iter().map(|o| o.id).collect();
                let lines = order_items::Entity::find()
                    .filter(order_items::Column::OrderId.is_in(sold))
                    .find_also_related(product_variants::Entity)
                    .all(&ctx.db)
                    .await
                    .map_err(|e| e.to_string())?;
                let names: std::collections::HashMap<i64, String> = products::Entity::find()
                    .all(&ctx.db)
                    .await
                    .map_err(|e| e.to_string())?
                    .into_iter()
                    .map(|p| (p.id, p.name))
                    .collect();
                let mut totals = BTreeMap::new();
                for (line, variant) in lines {
                    if let Some(name) = variant.and_then(|v| names.get(&v.product_id)) {
                        *totals.entry(name.clone()).or_insert(0.0) += line.quantity as f64;
                    }
                }
                let mut best: Vec<(String, f64)> = totals.into_iter().collect();
                best.sort_by(|a, b| b.1.total_cmp(&a.1));
                best.truncate(5);
                Ok(best)
            },
        ))
        .card(
            Card::table(
                "latest_orders",
                "Latest orders",
                &[
                    ("code", "Order"),
                    ("customer", "Customer"),
                    ("status", "Status"),
                    ("total", "Total (₫)"),
                ],
                |ctx| async move {
                    let latest = orders::Entity::find()
                        .find_also_related(customers::Entity)
                        .order_by_desc(orders::Column::OrderedAt)
                        .limit(8)
                        .all(&ctx.db)
                        .await
                        .map_err(|e| e.to_string())?;
                    Ok(latest
                        .into_iter()
                        .map(|(order, customer)| {
                            CardRow::new([
                                json!(order.code),
                                json!(customer.map(|c| c.name)),
                                json!(order.status),
                                json!(order.total),
                            ])
                            .record(order.id)
                        })
                        .collect())
                },
            )
            .row_links("orders"),
        )
}
