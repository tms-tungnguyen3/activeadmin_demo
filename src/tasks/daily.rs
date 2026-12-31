//! What time does on its own: `cargo loco task daily`, once a day from cron.
//! A second run on the same day finds nothing left to do.

use chrono::{Months, NaiveDate, Utc};
use loco_rs::prelude::*;
use sea_orm::{ColumnTrait, DatabaseTransaction, EntityTrait, QueryFilter, TransactionTrait};

use crate::{
    admin::{kit, saas},
    models::_entities::{contracts, plans, posts, saas_invoices, subscriptions, tuition_payments},
};

pub struct Daily;

fn text(message: String) -> Error {
    Error::string(&message)
}

async fn set(txn: &DatabaseTransaction, table: &str, id: i64, status: &str) -> Result<()> {
    kit::update(txn, table, id, vec![("status", status.into())])
        .await
        .map_err(text)?;
    Ok(())
}

async fn event(txn: &DatabaseTransaction, subscription: i64, what: &str) -> Result<()> {
    kit::insert(
        txn,
        "subscription_events",
        vec![
            ("subscription_id", subscription.into()),
            ("event", what.into()),
            ("detail", "daily task".into()),
        ],
    )
    .await
    .map_err(text)?;
    Ok(())
}

async fn publish_posts(txn: &DatabaseTransaction) -> Result<usize> {
    let now = Utc::now().fixed_offset();
    let due = posts::Entity::find()
        .filter(posts::Column::Status.eq("scheduled"))
        .filter(posts::Column::PublishAt.lte(now))
        .all(txn)
        .await?;
    for post in &due {
        set(txn, "posts", post.id, "published").await?;
        let at = post.publish_at.unwrap_or(now);
        kit::update(txn, "posts", post.id, vec![("published_at", at.into())])
            .await
            .map_err(text)?;
    }
    Ok(due.len())
}

async fn end_trials(txn: &DatabaseTransaction, today: NaiveDate) -> Result<usize> {
    let over = subscriptions::Entity::find()
        .filter(subscriptions::Column::Status.eq("trialing"))
        .filter(subscriptions::Column::TrialEndsOn.lt(today))
        .all(txn)
        .await?;
    for subscription in &over {
        set(txn, "subscriptions", subscription.id, "expired").await?;
        event(txn, subscription.id, "trial_ended").await?;
    }
    Ok(over.len())
}

/// Bills each subscription whose renewal day has come and moves that day on.
async fn renew(txn: &DatabaseTransaction, today: NaiveDate) -> Result<usize> {
    let due = subscriptions::Entity::find()
        .filter(subscriptions::Column::Status.eq("active"))
        .filter(subscriptions::Column::RenewsOn.lte(today))
        .all(txn)
        .await?;
    let plans = plans::Entity::find().all(txn).await?;
    for subscription in &due {
        let (Some(plan), Some(mut next)) = (
            plans.iter().find(|p| p.id == subscription.plan_id),
            subscription.renews_on,
        ) else {
            continue;
        };
        let months = Months::new(if plan.interval == "yearly" { 12 } else { 1 });
        while next <= today {
            next = next.checked_add_months(months).unwrap_or(NaiveDate::MAX);
        }
        saas::bill(txn, subscription.id).await.map_err(text)?;
        kit::update(
            txn,
            "subscriptions",
            subscription.id,
            vec![("renews_on", next.into())],
        )
        .await
        .map_err(text)?;
    }
    Ok(due.len())
}

async fn chase_invoices(txn: &DatabaseTransaction, today: NaiveDate) -> Result<usize> {
    let late = saas_invoices::Entity::find()
        .filter(saas_invoices::Column::Status.eq("open"))
        .filter(saas_invoices::Column::DueOn.lt(today))
        .all(txn)
        .await?;
    for invoice in &late {
        set(txn, "saas_invoices", invoice.id, "failed").await?;
        let subscription = subscriptions::Entity::find_by_id(invoice.subscription_id)
            .one(txn)
            .await?;
        if subscription.is_some_and(|s| s.status == "active") {
            set(txn, "subscriptions", invoice.subscription_id, "past_due").await?;
            event(txn, invoice.subscription_id, "payment_failed").await?;
        }
    }
    Ok(late.len())
}

async fn overdue_tuition(txn: &DatabaseTransaction, today: NaiveDate) -> Result<usize> {
    let late = tuition_payments::Entity::find()
        .filter(tuition_payments::Column::Status.eq("unpaid"))
        .filter(tuition_payments::Column::DueOn.lt(today))
        .all(txn)
        .await?;
    for bill in &late {
        set(txn, "tuition_payments", bill.id, "overdue").await?;
    }
    Ok(late.len())
}

async fn expire_contracts(txn: &DatabaseTransaction, today: NaiveDate) -> Result<usize> {
    let over = contracts::Entity::find()
        .filter(contracts::Column::Status.eq("active"))
        .filter(contracts::Column::EndsOn.lt(today))
        .all(txn)
        .await?;
    for contract in &over {
        set(txn, "contracts", contract.id, "expired").await?;
    }
    Ok(over.len())
}

#[async_trait]
impl Task for Daily {
    fn task(&self) -> TaskInfo {
        TaskInfo {
            name: "daily".to_string(),
            detail: "Publish, expire, bill and mark overdue what has come due".to_string(),
        }
    }

    async fn run(&self, ctx: &AppContext, _vars: &task::Vars) -> Result<()> {
        let today = Utc::now().date_naive();
        let txn = ctx.db.begin().await?;
        let posts = publish_posts(&txn).await?;
        let trials = end_trials(&txn, today).await?;
        let renewed = renew(&txn, today).await?;
        let invoices = chase_invoices(&txn, today).await?;
        let tuition = overdue_tuition(&txn, today).await?;
        let contracts = expire_contracts(&txn, today).await?;
        txn.commit().await?;
        println!(
            "Published {posts} posts, ended {trials} trials, billed {renewed} renewals, \
             marked {invoices} invoices and {tuition} tuition bills overdue, expired {contracts} contracts."
        );
        Ok(())
    }
}
