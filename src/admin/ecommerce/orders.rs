//! Orders and their workflow:
//! pending → confirmed → processing → shipped → delivered, cancelled before
//! shipping, or refunded after it. Confirming takes the stock.

use activeadmin::{Action, CustomFilter, Field, GridCard, Nested, Resource, Tone};
use chrono::Utc;
use sea_orm::{
    sea_query::Expr, ColumnTrait, Condition, DatabaseConnection, DatabaseTransaction, EntityTrait,
    QueryFilter,
};

use super::{money, number, PATH};
use crate::admin::kit::{self, flow, step, Choice, Done, Step};
use crate::admin::stock;
use crate::models::_entities::orders::{ActiveModel, Column, Entity};
use crate::models::_entities::{coupons, order_items};

pub const PENDING: &str = "pending";
const CONFIRMED: &str = "confirmed";
const PROCESSING: &str = "processing";
const SHIPPED: &str = "shipped";
const DELIVERED: &str = "delivered";
const CANCELLED: &str = "cancelled";
const REFUNDED: &str = "refunded";

pub const STATUSES: &[Choice] = &[
    (PENDING, "Pending", Tone::Warning),
    (CONFIRMED, "Confirmed", Tone::Info),
    (PROCESSING, "Processing", Tone::Info),
    (SHIPPED, "Shipped", Tone::Info),
    (DELIVERED, "Delivered", Tone::Success),
    (CANCELLED, "Cancelled", Tone::Danger),
    (REFUNDED, "Refunded", Tone::Neutral),
];

/// Value added tax, in percent, charged after the discount.
const TAX_PERCENT: i64 = 10;

/// An amount as `₫1,250,000`, the way the English list writes it.
fn dong(amount: i64) -> String {
    let digits = amount.unsigned_abs().to_string();
    let mut grouped = String::new();
    for (i, digit) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            grouped.push(',');
        }
        grouped.push(digit);
    }
    format!("{}₫{grouped}", if amount < 0 { "-" } else { "" })
}

/// What a coupon takes off `subtotal`.
pub fn discount_of(coupon: &coupons::Model, subtotal: i64) -> Result<i64, String> {
    let today = Utc::now().date_naive();
    if !coupon.active || coupon.expires_on.is_some_and(|day| day < today) {
        return Err(format!("coupon {} is no longer valid", coupon.code));
    }
    if subtotal < coupon.min_total {
        return Err(format!(
            "coupon {} needs at least {}",
            coupon.code,
            dong(coupon.min_total)
        ));
    }
    let off = if coupon.kind == "percent" {
        subtotal * coupon.value.clamp(0, 100) / 100
    } else {
        coupon.value
    };
    Ok(off.clamp(0, subtotal))
}

/// Writes the order's amounts from its lines and coupon.
pub async fn recalculate(db: &DatabaseConnection, id: i64) -> Result<(), String> {
    let fail = |e: sea_orm::DbErr| e.to_string();
    let Some(order) = Entity::find_by_id(id).one(db).await.map_err(fail)? else {
        return Ok(());
    };
    let lines = order_items::Entity::find()
        .filter(order_items::Column::OrderId.eq(id))
        .all(db)
        .await
        .map_err(fail)?;
    let subtotal: i64 = lines.iter().map(|line| line.line_total).sum();
    // A coupon that doesn't apply leaves no discount; `confirm` says why.
    let discount = match order.coupon_id {
        Some(coupon) => coupons::Entity::find_by_id(coupon)
            .one(db)
            .await
            .map_err(fail)?
            .and_then(|coupon| discount_of(&coupon, subtotal).ok())
            .unwrap_or(0),
        None => order.discount.clamp(0, subtotal),
    };
    let tax = (subtotal - discount) * TAX_PERCENT / 100;
    Entity::update_many()
        .col_expr(Column::Discount, Expr::value(discount))
        .col_expr(Column::Subtotal, Expr::value(subtotal))
        .col_expr(Column::Tax, Expr::value(tax))
        .col_expr(Column::Total, Expr::value(subtotal - discount + tax))
        .filter(Column::Id.eq(id))
        .exec(db)
        .await
        .map_err(fail)?;
    money::bill(db, id).await
}

/// Takes each line's units from the warehouses.
async fn sell(txn: &DatabaseTransaction, order: i64) -> Result<(), String> {
    let code: String = kit::get(txn, "orders", order, "code").await?;
    let lines = order_items::Entity::find()
        .filter(order_items::Column::OrderId.eq(order))
        .all(txn)
        .await
        .map_err(|e| e.to_string())?;
    if lines.is_empty() {
        return Err("This order has no lines".into());
    }
    for line in lines {
        stock::take(txn, line.variant_id, line.quantity, "sale", &code).await?;
    }
    Ok(())
}

/// Puts them back. An order sold before the warehouses kept books goes to the
/// first one.
async fn restock(txn: &DatabaseTransaction, order: i64) -> Result<(), String> {
    let code: String = kit::get(txn, "orders", order, "code").await?;
    if stock::give_back(txn, &code).await? {
        return Ok(());
    }
    let lines = order_items::Entity::find()
        .filter(order_items::Column::OrderId.eq(order))
        .all(txn)
        .await
        .map_err(|e| e.to_string())?;
    for line in lines {
        stock::receive(txn, line.variant_id, line.quantity, &code).await?;
    }
    Ok(())
}

fn confirm(txn: &DatabaseTransaction, id: i64, _was: String) -> Done<'_> {
    Box::pin(async move {
        if let Ok(coupon) = kit::get::<i64, _>(txn, "orders", id, "coupon_id").await {
            let coupon = coupons::Entity::find_by_id(coupon)
                .one(txn)
                .await
                .map_err(|e| e.to_string())?
                .ok_or("the coupon is gone")?;
            discount_of(&coupon, kit::get(txn, "orders", id, "subtotal").await?)?;
        }
        sell(txn, id).await
    })
}

fn cancel(txn: &DatabaseTransaction, id: i64, was: String) -> Done<'_> {
    Box::pin(async move {
        if was != PENDING {
            restock(txn, id).await?;
        }
        money::give_up(txn, id, "Order cancelled").await
    })
}

fn ship(txn: &DatabaseTransaction, id: i64, _was: String) -> Done<'_> {
    Box::pin(async move {
        money::may_ship(txn, id).await?;
        let code: String = kit::get(txn, "orders", id, "code").await?;
        kit::insert(
            txn,
            "shipments",
            vec![
                ("order_id", id.into()),
                ("carrier", "Giao Hàng Nhanh".into()),
                ("tracking", format!("GHN-{code}").into()),
                ("status", "in_transit".into()),
                ("shipped_at", Utc::now().fixed_offset().into()),
            ],
        )
        .await
        .map(|_| ())
    })
}

fn deliver(txn: &DatabaseTransaction, id: i64, _was: String) -> Done<'_> {
    Box::pin(async move {
        use crate::models::_entities::shipments;
        money::collect_on_delivery(txn, id).await?;
        shipments::Entity::update_many()
            .col_expr(shipments::Column::Status, Expr::value("delivered"))
            .col_expr(
                shipments::Column::DeliveredAt,
                Expr::value(Utc::now().fixed_offset()),
            )
            .filter(shipments::Column::OrderId.eq(id))
            .exec(txn)
            .await
            .map(|_| ())
            .map_err(|e| e.to_string())
    })
}

/// Gives the stock back and asks for the money paid to be returned.
fn refund(txn: &DatabaseTransaction, id: i64, _was: String) -> Done<'_> {
    Box::pin(async move {
        restock(txn, id).await?;
        money::give_up(txn, id, "Order refunded").await
    })
}

const STEPS: &[Step] = &[
    step("confirm", "Confirm", &[PENDING], CONFIRMED).then(confirm),
    step("process", "Start packing", &[CONFIRMED], PROCESSING),
    step("ship", "Ship", &[PROCESSING], SHIPPED).then(ship),
    step("deliver", "Deliver", &[SHIPPED], DELIVERED).then(deliver),
    step(
        "cancel",
        "Cancel",
        &[PENDING, CONFIRMED, PROCESSING],
        CANCELLED,
    )
    .then(cancel),
    step("refund", "Refund", &[SHIPPED, DELIVERED], REFUNDED).then(refund),
];

/// Ranges of the order total, for the "Order size" filter.
fn size(value: &str) -> Condition {
    let all = Condition::all();
    match value {
        "small" => all.add(Column::Total.lt(1_000_000)),
        "medium" => all
            .add(Column::Total.gte(1_000_000))
            .add(Column::Total.lt(5_000_000)),
        "large" => all.add(Column::Total.gte(5_000_000)),
        _ => all,
    }
}

pub fn resource() -> Resource {
    let resource = Resource::new::<Entity, ActiveModel>("orders", "Orders")
        .title("code")
        .default_sort_desc("ordered_at")
        .field(Field::text("code").readonly().searchable().sortable())
        .field(kit::link("customer_id", "customers", "name"))
        .field(
            Field::belongs_to("coupon_id", "coupons", "code")
                .optional()
                .hidden_by_default(),
        )
        .sidebar([
            kit::status(STATUSES).component("order-steps"),
            Field::datetime("ordered_at")
                .optional()
                .filterable()
                .sortable(),
        ])
        .panel(
            "Amounts",
            [
                kit::vnd("subtotal").readonly().hidden_by_default(),
                kit::vnd("discount")
                    .optional()
                    .default(0)
                    .hidden_by_default(),
                kit::vnd("tax").readonly().hidden_by_default(),
                kit::vnd("total").readonly().filterable(),
            ],
        )
        .field(Field::textarea("note"))
        .filter(CustomFilter::select(
            "size",
            "Order size",
            &[
                ("small", "Under 1M"),
                ("medium", "1M to 5M"),
                ("large", "Over 5M"),
            ],
            size,
        ))
        .timeline("ordered_at")
        .kanban("status", |row| GridCard {
            title: row["code"].as_str().unwrap_or_default().to_owned(),
            body: row["total"].as_i64().map(dong),
            cover: None,
            badge: None,
        })
        .count_scopes()
        .has_many("order_items", "order_id")
        .nested(Nested::on_form().limit(50))
        .has_many("payments", "order_id")
        .has_many("shipments", "order_id")
        .has_many("refunds", "order_id")
        .before_save(|mut order| async move {
            let missing = |key: &str| order.values.get(key).is_none_or(|v| v.is_null());
            if order.is_new() {
                let code = uuid::Uuid::new_v4().simple().to_string()[..8].to_uppercase();
                let undated = missing("ordered_at");
                let free = missing("discount");
                order.set("code", format!("ORD-{code}"));
                order.set("status", PENDING);
                if undated {
                    order.set("ordered_at", Utc::now().to_rfc3339());
                }
                if free {
                    order.set("discount", 0);
                }
            } else if let Some(before) = &order.before {
                let changed = |key: &str| {
                    order.values.get(key).is_some_and(|value| {
                        number(value)
                            .map_or(*value != before[key], |n| number(&before[key]) != Some(n))
                    })
                };
                let locked = ["customer_id", "coupon_id", "discount"];
                if before["status"] != PENDING && locked.into_iter().any(changed) {
                    return Err("Only a pending order can change its customer or discount".into());
                }
            }
            Ok(order)
        })
        // Also covers an edit that changes the discount and no line.
        .after_save(|order| async move {
            match number(&order.record["id"]) {
                Some(id) => recalculate(&order.ctx.db, id).await,
                None => Ok(()),
            }
        })
        // An unpaid bill goes with its order.
        .before_delete(|order| async move {
            match number(&order.record["id"]) {
                Some(id) => money::drop_bill(&order.ctx.db, id).await,
                None => Ok(()),
            }
        })
        // Deleting a confirmed order would lose the stock it took.
        .authorize_record(|_, _, action, order| async move {
            action != Action::Delete || order["status"] == PENDING || order["status"] == CANCELLED
        })
        .scope(PENDING, "Pending", || {
            Condition::all().add(Column::Status.eq(PENDING))
        })
        .scope("open", "In progress", || {
            Condition::all().add(Column::Status.is_in([CONFIRMED, PROCESSING, SHIPPED]))
        })
        .scope(DELIVERED, "Delivered", || {
            Condition::all().add(Column::Status.eq(DELIVERED))
        })
        .exportable()
        .icon("heroicon:shopping-bag");
    let resource = flow(resource, PATH, "orders", STEPS);
    // Who may press the buttons follows who may edit: admins and staff.
    resource.with(super::sales)
}
