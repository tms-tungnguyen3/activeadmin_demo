use activeadmin::{CustomAction, Field, Id, Resource};
use sea_orm::{ColumnTrait, Condition, TransactionTrait};

use crate::admin::stock;

use crate::models::_entities::product_variants::{ActiveModel, Column, Entity};

pub fn resource() -> Resource {
    Resource::new::<Entity, ActiveModel>("product_variants", "Variants")
        .title("sku")
        .field(Field::belongs_to("product_id", "products", "name").filterable())
        .field(Field::text("sku").unique().searchable().sortable())
        .field(Field::text("size"))
        .field(Field::text("color"))
        .field(
            Field::money("price")
                .currency("VND")
                .filterable()
                .sortable(),
        )
        .field(
            Field::number("stock")
                .min(0)
                .default(0)
                .sortable()
                .filterable()
                .registered_component("stock-level"),
        )
        .action(
            CustomAction::with_input("receive", "Receive stock", |ctx, ids, input| async move {
                let units = input["units"].as_i64().unwrap_or(0);
                let txn = ctx.db.begin().await.map_err(|e| e.to_string())?;
                for id in ids.iter().copied().filter_map(Id::as_i64) {
                    stock::receive(&txn, id, units, "shop").await?;
                }
                txn.commit().await.map_err(|e| e.to_string())?;
                Ok(format!("Received {units} of each"))
            })
            .field(Field::number("units").min(1).required()),
        )
        // A total typed here is booked in the warehouses.
        .after_save(|variant| async move {
            let (Some(id), Some(want)) = (
                super::number(&variant.record["id"]),
                super::number(&variant.record["stock"]),
            ) else {
                return Ok(());
            };
            let txn = variant.ctx.db.begin().await.map_err(|e| e.to_string())?;
            stock::set_total(&txn, id, want).await?;
            txn.commit().await.map_err(|e| e.to_string())
        })
        .scope("low", "Low stock", || {
            Condition::all().add(Column::Stock.lt(super::dashboard::LOW_STOCK))
        })
        .scope("out", "Out of stock", || {
            Condition::all().add(Column::Stock.eq(0))
        })
        .count_scopes()
        .icon("heroicon:swatch")
        .with(super::catalog)
}
