//! The lines of an order. They are edited on the order's own form, and only
//! while the order is pending.

use activeadmin::{Action, Context, Field, Resource};
use sea_orm::EntityTrait;

use super::{number, orders, role, Role};
use crate::models::_entities::order_items::{ActiveModel, Entity};
use crate::models::_entities::{orders as order_rows, product_variants};

/// Refuses a change to the lines of an order that is no longer pending.
async fn still_pending(ctx: &Context, order: Option<i64>) -> Result<(), String> {
    // A line of an order being created has no order yet.
    let Some(order) = order else { return Ok(()) };
    let order = order_rows::Entity::find_by_id(order)
        .one(&ctx.db)
        .await
        .map_err(|e| e.to_string())?;
    match order {
        Some(order) if order.status != orders::PENDING => {
            Err("The lines can only be changed while the order is pending".into())
        }
        _ => Ok(()),
    }
}

pub fn resource() -> Resource {
    Resource::new::<Entity, ActiveModel>("order_items", "Order items")
        .field(Field::belongs_to("order_id", "orders", "code"))
        .field(Field::belongs_to("variant_id", "product_variants", "sku"))
        .field(Field::number("quantity").min(1).default(1))
        .field(Field::money("unit_price").currency("VND").readonly())
        .field(Field::money("line_total").currency("VND").readonly())
        .before_save(|mut line| async move {
            let stored = |key: &str| line.before.as_ref().and_then(|row| number(&row[key]));
            let sent = |key: &str| line.values.get(key).and_then(number);
            let order = stored("order_id").or_else(|| sent("order_id"));
            let variant = sent("variant_id").or_else(|| stored("variant_id"));
            let quantity = sent("quantity").or_else(|| stored("quantity"));
            let price = if variant == stored("variant_id") {
                stored("unit_price")
            } else {
                None
            };
            still_pending(&line.ctx, order).await?;
            let (Some(variant), Some(quantity)) = (variant, quantity) else {
                return Err("A line needs a variant and a quantity".into());
            };
            // The price is copied once, so a later price change leaves old orders alone.
            let price = match price {
                Some(price) => price,
                None => {
                    product_variants::Entity::find_by_id(variant)
                        .one(&line.ctx.db)
                        .await
                        .map_err(|e| e.to_string())?
                        .ok_or("There is no such variant")?
                        .price
                }
            };
            let total = price
                .checked_mul(quantity)
                .ok_or("The amount is too large")?;
            line.set("unit_price", price);
            line.set("line_total", total);
            Ok(line)
        })
        .before_delete(|line| async move {
            still_pending(&line.ctx, number(&line.record["order_id"])).await
        })
        .after_save(|line| async move {
            match number(&line.record["order_id"]) {
                Some(order) => orders::recalculate(&line.ctx.db, order).await,
                None => Ok(()),
            }
        })
        .after_delete(|line| async move {
            match number(&line.record["order_id"]) {
                Some(order) => orders::recalculate(&line.ctx.db, order).await,
                None => Ok(()),
            }
        })
        .hide_from_menu()
        .authorize(|ctx, pid, action| async move {
            // Staff may take a line off a pending order, so deleting is theirs too.
            match role(&ctx, &pid).await {
                Some(Role::Admin | Role::Staff) => true,
                Some(Role::Viewer) => action == Action::Read,
                None => false,
            }
        })
}
