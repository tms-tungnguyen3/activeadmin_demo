//! The data of the shop's own screens: the fulfilment board and stock report.

use std::collections::HashMap;

use activeadmin::Context;
use activeadmin::{ActiveAdmin, Page};
use sea_orm::{ColumnTrait, EntityTrait, PaginatorTrait, QueryFilter, QueryOrder, QuerySelect};
use serde_json::{json, Value};

use crate::models::_entities::{
    customers, order_items, orders, payments, product_variants, products,
};

fn fail(error: sea_orm::DbErr) -> String {
    error.to_string()
}

/// Status, column title, the next step's button and its action.
const STAGES: [(&str, &str, &str, &str); 4] = [
    ("pending", "To confirm", "Confirm", "confirm"),
    ("confirmed", "To pick", "Start packing", "process"),
    ("processing", "To ship", "Ship", "ship"),
    ("shipped", "On the way", "Delivered", "deliver"),
];

async fn board(ctx: Context) -> Result<Value, String> {
    let mut stages = Vec::new();
    for (status, label, next, action) in STAGES {
        let waiting = orders::Entity::find().filter(orders::Column::Status.eq(status));
        let total = waiting.clone().count(&ctx.db).await.map_err(fail)?;
        // The longest waiting first.
        let oldest = waiting
            .find_also_related(customers::Entity)
            .order_by_asc(orders::Column::OrderedAt)
            .limit(8)
            .all(&ctx.db)
            .await
            .map_err(fail)?;
        let lines = order_items::Entity::find()
            .filter(order_items::Column::OrderId.is_in(oldest.iter().map(|(o, _)| o.id)))
            .find_also_related(product_variants::Entity)
            .all(&ctx.db)
            .await
            .map_err(fail)?;
        let bills = payments::Entity::find()
            .filter(payments::Column::OrderId.is_in(oldest.iter().map(|(o, _)| o.id)))
            .all(&ctx.db)
            .await
            .map_err(fail)?;
        let cards: Vec<Value> = oldest
            .into_iter()
            .map(|(order, customer)| {
                let lines: Vec<Value> = lines
                    .iter()
                    .filter(|(line, _)| line.order_id == order.id)
                    .map(|(line, variant)| {
                        json!({ "quantity": line.quantity, "sku": variant.as_ref().map(|v| &v.sku) })
                    })
                    .collect();
                json!({
                    "id": order.id,
                    "code": order.code,
                    "customer": customer.map(|c| c.name),
                    "at": order.ordered_at,
                    "total": order.total,
                    "lines": lines,
                    "payment": bills.iter().find(|p| p.order_id == order.id).map(|p| {
                        json!({ "method": p.method, "paid": p.status == "paid" })
                    }),
                })
            })
            .collect();
        stages.push(json!({
            "label": label, "next": next, "action": action, "total": total, "orders": cards,
        }));
    }
    Ok(json!({ "stages": stages }))
}

async fn stock(ctx: Context) -> Result<Value, String> {
    let all = product_variants::Entity::find()
        .order_by_asc(product_variants::Column::Stock)
        .all(&ctx.db)
        .await
        .map_err(fail)?;
    let names: HashMap<i64, String> = products::Entity::find()
        .all(&ctx.db)
        .await
        .map_err(fail)?
        .into_iter()
        .map(|p| (p.id, p.name))
        .collect();
    let low: Vec<Value> = all
        .iter()
        .filter(|v| v.stock < super::dashboard::LOW_STOCK)
        .take(50)
        .map(|v| json!({ "id": v.id, "sku": v.sku, "product": names.get(&v.product_id), "stock": v.stock }))
        .collect();
    Ok(json!({
        "units": all.iter().map(|v| v.stock).sum::<i64>(),
        "value": all.iter().map(|v| v.stock * v.price).sum::<i64>(),
        "low": low,
    }))
}

pub fn pages(panel: ActiveAdmin) -> ActiveAdmin {
    panel
        .page(
            Page::new("fulfilment", "Fulfilment")
                .group("Sales")
                .icon("heroicon:queue-list")
                .load(|request| board(request.ctx)),
        )
        .page(
            Page::new("stock-report", "Stock report")
                .group("Catalog")
                .icon("heroicon:chart-bar")
                .load(|request| stock(request.ctx)),
        )
}
