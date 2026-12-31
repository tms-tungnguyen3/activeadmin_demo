//! The data of the stock matrix: every SKU against every warehouse.

use std::collections::{BTreeMap, HashMap};

use activeadmin::Context;
use activeadmin::{ActiveAdmin, Page};
use sea_orm::{EntityTrait, QueryOrder};
use serde_json::{json, Value};

use crate::models::_entities::{inventory_levels, product_variants, products, warehouses};

fn fail(error: sea_orm::DbErr) -> String {
    error.to_string()
}

async fn matrix(ctx: Context, low_only: bool) -> Result<Value, String> {
    let places = warehouses::Entity::find()
        .order_by_asc(warehouses::Column::Id)
        .all(&ctx.db)
        .await
        .map_err(fail)?;
    let levels = inventory_levels::Entity::find()
        .all(&ctx.db)
        .await
        .map_err(fail)?;
    let variants: HashMap<i64, product_variants::Model> = product_variants::Entity::find()
        .all(&ctx.db)
        .await
        .map_err(fail)?
        .into_iter()
        .map(|v| (v.id, v))
        .collect();
    let names: HashMap<i64, String> = products::Entity::find()
        .all(&ctx.db)
        .await
        .map_err(fail)?
        .into_iter()
        .map(|p| (p.id, p.name))
        .collect();
    let mut by_sku: BTreeMap<i64, Vec<&inventory_levels::Model>> = BTreeMap::new();
    for level in &levels {
        by_sku.entry(level.variant_id).or_default().push(level);
    }
    let value: i64 = levels
        .iter()
        .filter_map(|l| Some(l.quantity * variants.get(&l.variant_id)?.price))
        .sum();
    let rows: Vec<Value> = by_sku
        .into_iter()
        .filter(|(_, held)| !low_only || held.iter().any(|l| l.quantity < l.reorder_at))
        .filter_map(|(id, held)| {
            let variant = variants.get(&id)?;
            let cells: Vec<Value> = places
                .iter()
                .map(|w| {
                    held.iter().find(|l| l.warehouse_id == w.id).map_or(
                        Value::Null,
                        |l| json!({ "quantity": l.quantity, "reorder": l.reorder_at }),
                    )
                })
                .collect();
            Some(json!({
                "id": id,
                "sku": variant.sku,
                "product": names.get(&variant.product_id),
                "cells": cells,
            }))
        })
        .collect();
    Ok(json!({
        "warehouses": places.iter().map(|w| &w.name).collect::<Vec<_>>(),
        "rows": rows,
        "value": value,
        "low_only": low_only,
    }))
}

pub fn pages(panel: ActiveAdmin) -> ActiveAdmin {
    panel.page(
        Page::new("stock-matrix", "Stock matrix")
            .group("Stock")
            .icon("heroicon:table-cells")
            .load(|request| {
                let low = request.params.contains_key("low");
                matrix(request.ctx, low)
            }),
    )
}
