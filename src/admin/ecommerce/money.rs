//! What an order owes, what was collected and what goes back.

use sea_orm::{ColumnTrait, ConnectionTrait, EntityTrait, QueryFilter};

use crate::admin::kit;
use crate::models::_entities::{payments, refunds};

fn fail(error: sea_orm::DbErr) -> String {
    error.to_string()
}

async fn of<C: ConnectionTrait>(db: &C, order: i64) -> Result<Vec<payments::Model>, String> {
    payments::Entity::find()
        .filter(payments::Column::OrderId.eq(order))
        .all(db)
        .await
        .map_err(fail)
}

/// Keeps a pending order's bill: cash on delivery until someone says
/// otherwise, always for the order's total.
pub async fn bill<C: ConnectionTrait>(db: &C, order: i64) -> Result<(), String> {
    let status: String = kit::get(db, "orders", order, "status").await?;
    if status != "pending" {
        return Ok(());
    }
    let total: i64 = kit::get(db, "orders", order, "total").await?;
    let all = of(db, order).await?;
    if all.is_empty() {
        kit::insert(
            db,
            "payments",
            vec![
                ("order_id", order.into()),
                ("method", "cod".into()),
                ("amount", total.into()),
            ],
        )
        .await?;
    }
    for payment in all.iter().filter(|p| p.status == "pending") {
        kit::update(db, "payments", payment.id, vec![("amount", total.into())]).await?;
    }
    Ok(())
}

/// Only cash on delivery leaves the warehouse unpaid.
pub async fn may_ship<C: ConnectionTrait>(db: &C, order: i64) -> Result<(), String> {
    let total: i64 = kit::get(db, "orders", order, "total").await?;
    let all = of(db, order).await?;
    let paid: i64 = all
        .iter()
        .filter(|p| p.status == "paid")
        .map(|p| p.amount)
        .sum();
    let cash = all
        .iter()
        .any(|p| p.status == "pending" && p.method == "cod");
    if all.is_empty() || cash || paid >= total {
        Ok(())
    } else {
        Err("This order is not paid yet".into())
    }
}

/// The courier brings the cash back with the delivery.
pub async fn collect_on_delivery<C: ConnectionTrait>(db: &C, order: i64) -> Result<(), String> {
    for payment in of(db, order).await? {
        if payment.status == "pending" && payment.method == "cod" {
            let now = chrono::Utc::now().fixed_offset();
            kit::update(
                db,
                "payments",
                payment.id,
                vec![("status", "paid".into()), ("paid_at", now.into())],
            )
            .await?;
        }
    }
    Ok(())
}

/// The sale is off: what was never paid fails, what was paid is owed back.
pub async fn give_up<C: ConnectionTrait>(db: &C, order: i64, reason: &str) -> Result<(), String> {
    let mut paid = 0;
    for payment in of(db, order).await? {
        match payment.status.as_str() {
            "paid" => paid += payment.amount,
            "pending" => {
                kit::update(
                    db,
                    "payments",
                    payment.id,
                    vec![("status", "failed".into())],
                )
                .await?;
            }
            _ => {}
        }
    }
    if paid > 0 {
        kit::insert(
            db,
            "refunds",
            vec![
                ("order_id", order.into()),
                ("amount", paid.into()),
                ("reason", reason.into()),
            ],
        )
        .await?;
    }
    Ok(())
}

/// A refund was paid out: once it covers what came in, so is the payment.
pub async fn refunded<C: ConnectionTrait>(db: &C, refund: i64) -> Result<(), String> {
    let order: i64 = kit::get(db, "refunds", refund, "order_id").await?;
    let returned: i64 = refunds::Entity::find()
        .filter(refunds::Column::OrderId.eq(order))
        .filter(refunds::Column::Status.eq("paid"))
        .all(db)
        .await
        .map_err(fail)?
        .iter()
        .map(|r| r.amount)
        .sum();
    let paid: Vec<_> = of(db, order)
        .await?
        .into_iter()
        .filter(|p| p.status == "paid")
        .collect();
    if returned >= paid.iter().map(|p| p.amount).sum() {
        for payment in paid {
            kit::update(
                db,
                "payments",
                payment.id,
                vec![("status", "refunded".into())],
            )
            .await?;
        }
    }
    Ok(())
}

/// Removes the bill of an order being deleted, unless money moved.
pub async fn drop_bill<C: ConnectionTrait>(db: &C, order: i64) -> Result<(), String> {
    payments::Entity::delete_many()
        .filter(payments::Column::OrderId.eq(order))
        .filter(payments::Column::Status.is_in(["pending", "failed"]))
        .exec(db)
        .await
        .map(|_| ())
        .map_err(fail)
}
