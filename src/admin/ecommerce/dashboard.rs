//! The shop's front page, drawn by `assets/admin/ecommerce.js`.

use std::collections::{BTreeMap, HashMap};

use activeadmin::{ActiveAdmin, Card, DashboardCardContext};
use chrono::{Datelike, Duration, FixedOffset, Timelike, Utc};
use sea_orm::{ColumnTrait, DbErr, EntityTrait, QueryFilter};
use serde_json::{json, Value};

use crate::models::_entities::{customers, order_items, orders, product_variants, products};

/// Fewer than this many left is low stock.
pub const LOW_STOCK: i64 = 5;

/// The statuses that count as a sale.
const SOLD: [&str; 4] = ["confirmed", "processing", "shipped", "delivered"];

fn fail(error: DbErr) -> String {
    error.to_string()
}

async fn overview(card: DashboardCardContext) -> Result<Value, String> {
    let db = &card.app.db;
    let days: i64 = card.range.and_then(|r| r.parse().ok()).unwrap_or(30);
    let now = Utc::now();
    let mut all = orders::Entity::find().all(db).await.map_err(fail)?;
    all.sort_by_key(|o| std::cmp::Reverse(o.ordered_at));
    let sold: Vec<&orders::Model> = all
        .iter()
        .filter(|o| SOLD.contains(&o.status.as_str()))
        .collect();

    // This period and the one before it.
    let period = |ago: i64| {
        let until = now - Duration::days(days * ago);
        sold.iter()
            .filter(move |o| o.ordered_at > until - Duration::days(days) && o.ordered_at <= until)
    };
    let revenue: i64 = period(0).map(|o| o.total).sum();
    let previous: i64 = period(1).map(|o| o.total).sum();
    let count = period(0).count() as i64;
    let previous_count = period(1).count() as i64;

    // Columns of the period: days, or weeks for a long one.
    let step = if days > 120 { 7 } else { 1 };
    let daily: Vec<Value> = (0..days / step)
        .rev()
        .map(|ago| {
            let until = now - Duration::days(ago * step);
            let from = until - Duration::days(step);
            let sum: i64 = sold
                .iter()
                .filter(|o| o.ordered_at > from && o.ordered_at <= until)
                .map(|o| o.total)
                .sum();
            json!([until.format("%d/%m").to_string(), sum])
        })
        .collect();

    let mut months = BTreeMap::new();
    for order in &sold {
        *months
            .entry(order.ordered_at.format("%Y-%m").to_string())
            .or_insert(0) += order.total;
    }
    let months: Vec<(String, i64)> = months.into_iter().collect();
    let months = &months[months.len().saturating_sub(12)..];

    // When people order, in Vietnam's time: weekday by three-hour block.
    let local = FixedOffset::east_opt(7 * 3600).ok_or("no such offset")?;
    let mut hours = [[0i64; 8]; 7];
    for order in period(0) {
        let at = order.ordered_at.with_timezone(&local);
        hours[at.weekday().num_days_from_monday() as usize][at.hour() as usize / 3] += 1;
    }

    let mut stages: BTreeMap<&str, i64> = BTreeMap::new();
    for order in &all {
        *stages.entry(order.status.as_str()).or_insert(0) += 1;
    }

    let goods = products::Entity::find().all(db).await.map_err(fail)?;
    let variants = product_variants::Entity::find()
        .all(db)
        .await
        .map_err(fail)?;
    let lines = order_items::Entity::find()
        .filter(order_items::Column::OrderId.is_in(period(0).map(|o| o.id)))
        .all(db)
        .await
        .map_err(fail)?;
    let product_of: HashMap<i64, i64> = variants.iter().map(|v| (v.id, v.product_id)).collect();
    let mut units: HashMap<i64, i64> = HashMap::new();
    for line in lines {
        if let Some(product) = product_of.get(&line.variant_id) {
            *units.entry(*product).or_insert(0) += line.quantity;
        }
    }
    let mut units: Vec<(i64, i64)> = units.into_iter().collect();
    units.sort_by_key(|(id, n)| (std::cmp::Reverse(*n), *id));
    let best: Vec<Value> = units
        .into_iter()
        .take(5)
        .filter_map(|(id, n)| {
            let product = goods.iter().find(|p| p.id == id)?;
            Some(json!({
                "id": id, "name": product.name, "units": n, "image": product.image.is_some(),
            }))
        })
        .collect();

    let mut low: Vec<&product_variants::Model> =
        variants.iter().filter(|v| v.stock < LOW_STOCK).collect();
    low.sort_by_key(|v| (v.stock, v.id));
    let low_total = low.len();
    let low: Vec<Value> = low
        .into_iter()
        .take(6)
        .map(|v| json!({ "id": v.id, "sku": v.sku, "stock": v.stock }))
        .collect();

    let names: HashMap<i64, String> = customers::Entity::find()
        .all(db)
        .await
        .map_err(fail)?
        .into_iter()
        .map(|c| (c.id, c.name))
        .collect();
    let latest: Vec<Value> = all
        .iter()
        .take(7)
        .map(|o| {
            json!({
                "id": o.id, "code": o.code, "customer": names.get(&o.customer_id),
                "status": o.status, "total": o.total,
            })
        })
        .collect();

    Ok(json!({
        "days": days,
        "revenue": revenue,
        "previous": previous,
        "count": count,
        "average": revenue / count.max(1),
        "previous_average": previous / previous_count.max(1),
        "previous_count": previous_count,
        "total_revenue": sold.iter().map(|o| o.total).sum::<i64>(),
        "total_orders": all.len(),
        "daily": daily,
        "months": months,
        "hours": hours,
        "stages": stages,
        "best": best,
        "low": low,
        "low_total": low_total,
        "latest": latest,
    }))
}

pub fn cards(panel: ActiveAdmin) -> ActiveAdmin {
    panel.card(
        Card::custom("overview", "Overview", |card| async move {
            overview(card).await
        })
        .component("shop-board")
        .ranges(&[("30", "30 days"), ("90", "90 days"), ("365", "12 months")])
        .size(4, 1)
        .display_header(false),
    )
}
