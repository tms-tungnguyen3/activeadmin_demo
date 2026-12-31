//! The one book of stock, shared by the shop and the ERP.
//!
//! Each warehouse's quantity (`inventory_levels`) is the truth, and a
//! variant's `stock` is their total. Every change goes through [`change`].

use sea_orm::{
    sea_query::{Expr, ExprTrait},
    ColumnTrait, ConnectionTrait, EntityTrait, QueryFilter, QueryOrder,
};

use super::kit;
use crate::models::_entities::{inventory_levels, inventory_transactions, warehouses};

fn fail(error: sea_orm::DbErr) -> String {
    error.to_string()
}

/// The first warehouse, made when there is none.
async fn main_warehouse<C: ConnectionTrait>(db: &C) -> Result<i64, String> {
    let first = warehouses::Entity::find()
        .order_by_asc(warehouses::Column::Id)
        .one(db)
        .await
        .map_err(fail)?;
    match first {
        Some(warehouse) => Ok(warehouse.id),
        None => {
            kit::insert(
                db,
                "warehouses",
                vec![("name", "Main warehouse".into()), ("city", "—".into())],
            )
            .await
        }
    }
}

async fn levels_of<C: ConnectionTrait>(
    db: &C,
    variant: i64,
) -> Result<Vec<inventory_levels::Model>, String> {
    inventory_levels::Entity::find()
        .filter(inventory_levels::Column::VariantId.eq(variant))
        // The fullest first: that is where an order takes from.
        .order_by_desc(inventory_levels::Column::Quantity)
        .order_by_asc(inventory_levels::Column::WarehouseId)
        .all(db)
        .await
        .map_err(fail)
}

/// Adds `amount` to one warehouse, never below zero, writes it in both
/// histories and brings the variant's total up to date.
pub async fn change<C: ConnectionTrait>(
    db: &C,
    warehouse: i64,
    variant: i64,
    amount: i64,
    reason: &str,
    reference: &str,
) -> Result<(), String> {
    let level = levels_of(db, variant)
        .await?
        .into_iter()
        .find(|l| l.warehouse_id == warehouse);
    let have = level.as_ref().map_or(0, |l| l.quantity);
    if have + amount < 0 {
        return Err(format!("only {have} in stock"));
    }
    match level {
        Some(level) => {
            let quantity = Expr::col(inventory_levels::Column::Quantity).add(amount);
            kit::update(
                db,
                "inventory_levels",
                level.id,
                vec![("quantity", quantity)],
            )
            .await?;
        }
        None => {
            kit::insert(
                db,
                "inventory_levels",
                vec![
                    ("warehouse_id", warehouse.into()),
                    ("variant_id", variant.into()),
                    ("quantity", amount.into()),
                    ("reorder_at", 10.into()),
                ],
            )
            .await?;
        }
    }
    kit::insert(
        db,
        "inventory_transactions",
        vec![
            ("warehouse_id", warehouse.into()),
            ("variant_id", variant.into()),
            ("change", amount.into()),
            ("reason", reason.into()),
            ("reference", reference.into()),
        ],
    )
    .await?;
    kit::insert(
        db,
        "stock_movements",
        vec![
            ("variant_id", variant.into()),
            ("change", amount.into()),
            ("reason", reason.into()),
            ("reference", reference.into()),
        ],
    )
    .await?;
    refresh(db, variant).await
}

/// Writes the total of the warehouses on the variant.
pub async fn refresh<C: ConnectionTrait>(db: &C, variant: i64) -> Result<(), String> {
    let total: i64 = levels_of(db, variant)
        .await?
        .iter()
        .map(|l| l.quantity)
        .sum();
    kit::update(
        db,
        "product_variants",
        variant,
        vec![("stock", total.into())],
    )
    .await
    .map(|_| ())
}

/// Receives units into the first warehouse.
pub async fn receive<C: ConnectionTrait>(
    db: &C,
    variant: i64,
    units: i64,
    reference: &str,
) -> Result<(), String> {
    let warehouse = main_warehouse(db).await?;
    change(db, warehouse, variant, units, "received", reference).await
}

/// Takes units from as many warehouses as it needs, or none at all when the
/// caller's transaction is dropped on the error.
pub async fn take<C: ConnectionTrait>(
    db: &C,
    variant: i64,
    quantity: i64,
    reason: &str,
    reference: &str,
) -> Result<(), String> {
    let levels = levels_of(db, variant).await?;
    if levels.iter().map(|l| l.quantity).sum::<i64>() < quantity {
        return Err(format!("{reference} has not enough stock"));
    }
    let mut left = quantity;
    for level in levels {
        let part = Ord::min(left, level.quantity);
        if part > 0 {
            change(db, level.warehouse_id, variant, -part, reason, reference).await?;
            left -= part;
        }
    }
    Ok(())
}

/// Puts an order's units back where its sale took them from. Says whether
/// there was a sale on record.
pub async fn give_back<C: ConnectionTrait>(db: &C, reference: &str) -> Result<bool, String> {
    let sold = inventory_transactions::Entity::find()
        .filter(inventory_transactions::Column::Reference.eq(reference))
        .filter(inventory_transactions::Column::Reason.eq("sale"))
        .all(db)
        .await
        .map_err(fail)?;
    for row in &sold {
        change(
            db,
            row.warehouse_id,
            row.variant_id,
            -row.change,
            "return",
            reference,
        )
        .await?;
    }
    Ok(!sold.is_empty())
}

/// Makes the warehouses agree with a total typed on the variant.
pub async fn set_total<C: ConnectionTrait>(db: &C, variant: i64, want: i64) -> Result<(), String> {
    let have: i64 = levels_of(db, variant)
        .await?
        .iter()
        .map(|l| l.quantity)
        .sum();
    if want > have {
        let warehouse = main_warehouse(db).await?;
        change(
            db,
            warehouse,
            variant,
            want - have,
            "adjustment",
            "variant form",
        )
        .await
    } else if want < have {
        take(db, variant, have - want, "adjustment", "variant form").await
    } else {
        Ok(())
    }
}
