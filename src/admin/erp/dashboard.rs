//! The warehouse floor, drawn by `assets/admin/erp.js`.

use std::collections::{BTreeMap, HashMap};

use activeadmin::{ActiveAdmin, Card, DashboardCardContext};
use chrono::{Duration, Utc};
use sea_orm::{DbErr, EntityTrait, QueryOrder};
use serde_json::{json, Value};

use crate::models::_entities::{
    inventory_levels, inventory_transactions, product_variants, purchase_orders, warehouses,
};

fn fail(error: DbErr) -> String {
    error.to_string()
}

async fn overview(card: DashboardCardContext) -> Result<Value, String> {
    let db = &card.app.db;
    let variants: HashMap<i64, product_variants::Model> = product_variants::Entity::find()
        .all(db)
        .await
        .map_err(fail)?
        .into_iter()
        .map(|v| (v.id, v))
        .collect();
    let levels = inventory_levels::Entity::find()
        .order_by_asc(inventory_levels::Column::VariantId)
        .all(db)
        .await
        .map_err(fail)?;
    let price = |id: i64| variants.get(&id).map_or(0, |v| v.price);
    let sku = |id: i64| variants.get(&id).map(|v| v.sku.clone());

    let houses: Vec<Value> = warehouses::Entity::find()
        .order_by_asc(warehouses::Column::Id)
        .all(db)
        .await
        .map_err(fail)?
        .iter()
        .map(|w| {
            let held: Vec<&inventory_levels::Model> =
                levels.iter().filter(|l| l.warehouse_id == w.id).collect();
            let value: i64 = held.iter().map(|l| l.quantity * price(l.variant_id)).sum();
            let bins: Vec<Value> = held
                .iter()
                .map(|l| {
                    json!({
                        "id": l.variant_id, "sku": sku(l.variant_id),
                        "quantity": l.quantity, "reorder": l.reorder_at,
                    })
                })
                .collect();
            json!({ "name": w.name, "city": w.city, "value": value, "bins": bins })
        })
        .collect();

    let movements = inventory_transactions::Entity::find()
        .order_by_desc(inventory_transactions::Column::CreatedAt)
        .order_by_desc(inventory_transactions::Column::Id)
        .all(db)
        .await
        .map_err(fail)?;
    let today = Utc::now().date_naive();
    let flow: Vec<Value> = (0..30)
        .rev()
        .map(|ago| {
            let day = today - Duration::days(ago);
            // Opening balances are not goods moving.
            let on = movements.iter().filter(|m| {
                m.created_at.date_naive() == day && m.reference.as_deref() != Some("opening")
            });
            let into: i64 = on.clone().map(|m| m.change.max(0)).sum();
            let out: i64 = on.map(|m| (-m.change).max(0)).sum();
            json!({ "day": day.format("%d/%m").to_string(), "in": into, "out": out })
        })
        .collect();
    let latest: Vec<Value> = movements
        .iter()
        .take(8)
        .map(|m| {
            json!({
                "id": m.id, "sku": sku(m.variant_id), "reason": m.reason,
                "reference": m.reference, "change": m.change,
            })
        })
        .collect();

    // What the shelves gained or lost in value over the last thirty days.
    let since = Utc::now() - Duration::days(30);
    let net: i64 = movements
        .iter()
        .filter(|m| m.created_at > since && m.reference.as_deref() != Some("opening"))
        .map(|m| m.change * price(m.variant_id))
        .sum();
    let value: i64 = levels
        .iter()
        .map(|l| l.quantity * price(l.variant_id))
        .sum();

    let mut purchasing: BTreeMap<String, (i64, i64)> = BTreeMap::new();
    for order in purchase_orders::Entity::find()
        .all(db)
        .await
        .map_err(fail)?
    {
        let entry = purchasing.entry(order.status).or_default();
        entry.0 += 1;
        entry.1 += order.total;
    }

    Ok(json!({
        "value": value,
        "value_before": value - net,
        "out": levels.iter().filter(|l| l.quantity == 0).count(),
        "waiting_total": purchasing.get("submitted").map_or(0, |p| p.1),
        "skus": variants.len(),
        "low": levels.iter().filter(|l| l.quantity < l.reorder_at).count(),
        "waiting": purchasing.get("submitted").map_or(0, |p| p.0),
        "warehouses": houses,
        "flow": flow,
        "latest": latest,
        "purchasing": purchasing,
    }))
}

pub fn cards(panel: ActiveAdmin) -> ActiveAdmin {
    panel.card(
        Card::custom("overview", "Overview", |card| async move {
            overview(card).await
        })
        .component("erp-board")
        .size(4, 1)
        .display_header(false),
    )
}
