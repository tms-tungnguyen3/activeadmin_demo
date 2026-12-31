//! Raising a subscription's invoice and settling a change of plan.

use chrono::{Duration, NaiveDate, Utc};
use sea_orm::{ConnectionTrait, EntityTrait};

use crate::admin::kit;
use crate::models::_entities::{plans, subscriptions};

fn fail(error: sea_orm::DbErr) -> String {
    error.to_string()
}

fn days_of(plan: &plans::Model) -> i64 {
    if plan.interval == "yearly" {
        365
    } else {
        30
    }
}

/// An invoice for `amount`, less what the account has in credit.
async fn raise<C: ConnectionTrait>(db: &C, subscription: i64, amount: i64) -> Result<(), String> {
    let credit: i64 = kit::get(db, "subscriptions", subscription, "credit").await?;
    let used = credit.clamp(0, amount);
    if used > 0 {
        let left = vec![("credit", (credit - used).into())];
        kit::update(db, "subscriptions", subscription, left).await?;
    }
    let today = Utc::now().date_naive();
    let number = uuid::Uuid::new_v4().simple().to_string()[..8].to_uppercase();
    let mut values = vec![
        ("subscription_id", subscription.into()),
        ("number", format!("INV-{number}").into()),
        ("amount", (amount - used).into()),
        ("due_on", (today + Duration::days(14)).into()),
    ];
    // Credit covered all of it: nothing to collect.
    if used == amount {
        values.push(("status", "paid".into()));
        values.push(("paid_at", Utc::now().fixed_offset().into()));
    }
    kit::insert(db, "saas_invoices", values).await.map(|_| ())
}

/// Bills one period of the subscription's plan.
pub async fn bill<C: ConnectionTrait>(db: &C, subscription: i64) -> Result<(), String> {
    let plan: i64 = kit::get(db, "subscriptions", subscription, "plan_id").await?;
    let price: i64 = kit::get(db, "plans", plan, "price").await?;
    raise(db, subscription, price).await
}

/// Settles the rest of the paid period when the plan changes: the difference
/// is invoiced going up and kept as credit going down. A trial owes nothing.
pub async fn prorate<C: ConnectionTrait>(
    db: &C,
    subscription: i64,
    old: &plans::Model,
    new: &plans::Model,
) -> Result<i64, String> {
    let row = subscriptions::Entity::find_by_id(subscription)
        .one(db)
        .await
        .map_err(fail)?
        .ok_or("no such subscription")?;
    let today: NaiveDate = Utc::now().date_naive();
    let left = row.renews_on.map_or(0, |day| (day - today).num_days());
    if row.status == "trialing" || left <= 0 {
        return Ok(0);
    }
    let share = |plan: &plans::Model| plan.price * left.min(days_of(plan)) / days_of(plan);
    let difference = share(new) - share(old);
    if difference > 0 {
        raise(db, subscription, difference).await?;
    } else if difference < 0 {
        let credit = vec![("credit", (row.credit - difference).into())];
        kit::update(db, "subscriptions", subscription, credit).await?;
    }
    Ok(difference)
}
