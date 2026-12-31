use crate::admin::kit::{count_card, share_card};
use crate::models::_entities::{
    inventory_levels, inventory_transactions, product_variants, warehouses,
};
use activeadmin::{ActiveAdmin, Card, CardRow};
use sea_orm::EntityTrait;
use serde_json::json;

pub(super) async fn value_by_warehouse(
    db: &sea_orm::DatabaseConnection,
) -> Result<Vec<(String, f64)>, String> {
    let fail = |e: sea_orm::DbErr| e.to_string();
    let prices: std::collections::HashMap<i64, i64> = product_variants::Entity::find()
        .all(db)
        .await
        .map_err(fail)?
        .into_iter()
        .map(|v| (v.id, v.price))
        .collect();
    let levels = inventory_levels::Entity::find()
        .all(db)
        .await
        .map_err(fail)?;
    let all = warehouses::Entity::find().all(db).await.map_err(fail)?;
    Ok(all
        .into_iter()
        .map(|w| {
            let value: i64 = levels
                .iter()
                .filter(|l| l.warehouse_id == w.id)
                .map(|l| l.quantity * prices.get(&l.variant_id).copied().unwrap_or(0))
                .sum();
            (w.name, value as f64)
        })
        .collect())
}

pub(super) fn cards(panel: ActiveAdmin) -> ActiveAdmin {
    panel
        .card(
            Card::value("value", "Stock value", |ctx| async move {
                Ok(value_by_warehouse(&ctx.db)
                    .await?
                    .iter()
                    .map(|w| w.1)
                    .sum::<f64>() as i64)
            })
            .format(activeadmin::MetricFormat::Compact)
            .suffix(" ₫"),
        )
        .card(count_card("skus", "SKUs", "product_variants", None))
        .card(count_card("warehouses", "Warehouses", "warehouses", None))
        .card(Card::value("low", "Low stock", |ctx| async move {
            let rows = inventory_levels::Entity::find()
                .all(&ctx.db)
                .await
                .map_err(|e| e.to_string())?;
            Ok(rows.iter().filter(|l| l.quantity < l.reorder_at).count() as i64)
        }))
        .card(count_card(
            "waiting",
            "Orders to approve",
            "purchase_orders",
            Some(("status", "submitted")),
        ))
        .card(Card::bars(
            "by_warehouse",
            "Stock value by warehouse",
            |ctx| async move { value_by_warehouse(&ctx.db).await },
        ))
        .card(share_card(
            "purchasing",
            "Purchase orders",
            "purchase_orders",
            "status",
        ))
        .card(
            Card::table(
                "recent",
                "Latest movements",
                &[
                    ("reason", "Reason"),
                    ("reference", "Reference"),
                    ("change", "Change"),
                ],
                |ctx| async move {
                    use sea_orm::{QueryOrder, QuerySelect};
                    Ok(inventory_transactions::Entity::find()
                        .order_by_desc(inventory_transactions::Column::Id)
                        .limit(8)
                        .all(&ctx.db)
                        .await
                        .map_err(|e| e.to_string())?
                        .into_iter()
                        .map(|t| {
                            CardRow::new([json!(t.reason), json!(t.reference), json!(t.change)])
                                .record(t.id)
                        })
                        .collect())
                },
            )
            .row_links("inventory_transactions"),
        )
}
