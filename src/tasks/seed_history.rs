//! Older sales and stock movements, so the charts have a year and a month to
//! draw: `cargo loco task seed_history`. It only adds, and a second run adds
//! nothing.

use chrono::{Duration, Utc};
use loco_rs::prelude::*;
use sea_orm::{ColumnTrait, EntityTrait, PaginatorTrait, QueryFilter, QueryOrder, Value};

use crate::admin::kit;
use crate::models::_entities::{
    customers, inventory_levels, inventory_transactions, orders, product_variants,
};

pub struct SeedHistory;

#[async_trait]
impl Task for SeedHistory {
    fn task(&self) -> TaskInfo {
        TaskInfo {
            name: "seed_history".to_string(),
            detail: "A year of older orders and a month of stock movements".to_string(),
        }
    }

    async fn run(&self, ctx: &AppContext, _vars: &task::Vars) -> Result<()> {
        orders(ctx).await?;
        movements(ctx).await
    }
}

fn fail(message: String) -> Error {
    Error::string(&message)
}

/// The same "random" numbers on every run.
fn mix(seed: usize, limit: usize) -> usize {
    (seed.wrapping_mul(2_654_435_761) >> 7) % limit.max(1)
}

async fn orders(ctx: &AppContext) -> Result<()> {
    let old = Utc::now() - Duration::days(120);
    let already = orders::Entity::find()
        .filter(orders::Column::OrderedAt.lt(old))
        .count(&ctx.db)
        .await?;
    let buyers = customers::Entity::find()
        .order_by_asc(customers::Column::Id)
        .all(&ctx.db)
        .await?;
    let variants = product_variants::Entity::find()
        .order_by_asc(product_variants::Column::Id)
        .all(&ctx.db)
        .await?;
    if already > 0 || buyers.is_empty() || variants.is_empty() {
        return Ok(());
    }
    let txn = ctx.db.begin().await?;
    let mut number = 0;
    // Nine months before the three the demo starts with, each a bit busier
    // than the one before, with a bump before the new year.
    for month in 0..9usize {
        let count = 46 + month * 9 + if month == 1 { 40 } else { 0 };
        for i in 0..count {
            number += 1;
            let seed = number * 31 + i;
            let at = (Utc::now()
                - Duration::days((360 - month * 30 - mix(seed, 30)) as i64)
                - Duration::minutes(mix(seed + 3, 1440) as i64))
            .fixed_offset();
            let line = &variants[mix(seed + 5, variants.len())];
            let quantity = 1 + mix(seed + 7, 3) as i64;
            let subtotal = line.price * quantity;
            let tax = subtotal / 10;
            let total = subtotal + tax;
            let status = if mix(seed + 11, 100) < 7 {
                "cancelled"
            } else {
                "delivered"
            };
            let order = kit::insert(
                &txn,
                "orders",
                vec![
                    ("code", format!("ORD-H{number:05}").into()),
                    (
                        "customer_id",
                        Value::from(buyers[mix(seed + 13, buyers.len())].id),
                    ),
                    ("status", status.into()),
                    ("ordered_at", at.into()),
                    ("discount", 0i64.into()),
                    ("subtotal", subtotal.into()),
                    ("tax", tax.into()),
                    ("total", total.into()),
                    ("created_at", at.into()),
                    ("updated_at", at.into()),
                ],
            )
            .await
            .map_err(fail)?;
            kit::insert(
                &txn,
                "order_items",
                vec![
                    ("order_id", order.into()),
                    ("variant_id", Value::from(line.id)),
                    ("quantity", quantity.into()),
                    ("unit_price", line.price.into()),
                    ("line_total", subtotal.into()),
                    ("created_at", at.into()),
                    ("updated_at", at.into()),
                ],
            )
            .await
            .map_err(fail)?;
            if status == "delivered" {
                kit::insert(
                    &txn,
                    "payments",
                    vec![
                        ("order_id", order.into()),
                        (
                            "method",
                            ["bank", "momo", "card", "cod"][mix(seed, 4)].into(),
                        ),
                        ("status", "paid".into()),
                        ("amount", total.into()),
                        ("paid_at", at.into()),
                        ("created_at", at.into()),
                        ("updated_at", at.into()),
                    ],
                )
                .await
                .map_err(fail)?;
            }
        }
    }
    txn.commit().await?;
    println!("Added {number} older orders.");
    Ok(())
}

/// Goods that came in and went out again, so no stock level changes.
async fn movements(ctx: &AppContext) -> Result<()> {
    let already = inventory_transactions::Entity::find()
        .filter(inventory_transactions::Column::Reference.starts_with("H-"))
        .count(&ctx.db)
        .await?;
    let levels = inventory_levels::Entity::find()
        .order_by_asc(inventory_levels::Column::Id)
        .all(&ctx.db)
        .await?;
    if already > 0 || levels.is_empty() {
        return Ok(());
    }
    let txn = ctx.db.begin().await?;
    for i in 0..110usize {
        let level = &levels[mix(i * 17 + 1, levels.len())];
        let quantity = 4 + mix(i * 13 + 2, 40) as i64;
        let received = 3 + mix(i * 7 + 3, 26) as i64;
        let issued = received - 1 - mix(i, 3) as i64;
        for (ago, change, reason) in [
            (received, quantity, "receipt"),
            (issued.max(1), -quantity, "issue"),
        ] {
            let at = (Utc::now() - Duration::days(ago)).fixed_offset();
            kit::insert(
                &txn,
                "inventory_transactions",
                vec![
                    ("warehouse_id", Value::from(level.warehouse_id)),
                    ("variant_id", Value::from(level.variant_id)),
                    ("change", change.into()),
                    ("reason", reason.into()),
                    ("reference", format!("H-{i:04}").into()),
                    ("created_at", at.into()),
                    ("updated_at", at.into()),
                ],
            )
            .await
            .map_err(fail)?;
        }
    }
    txn.commit().await?;
    println!("Added a month of stock movements.");
    Ok(())
}
