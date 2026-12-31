//! The revenue observatory, drawn by `assets/admin/saas.js`.

use std::collections::HashMap;

use activeadmin::{ActiveAdmin, Card, DashboardCardContext};
use chrono::{Datelike, Duration, Months, NaiveDate, Utc};
use sea_orm::{DbErr, EntityTrait, QueryOrder, QuerySelect};
use serde_json::{json, Value};

use crate::models::_entities::{
    accounts, plans, saas_payments, subscription_events, subscriptions,
};

fn fail(error: DbErr) -> String {
    error.to_string()
}

fn monthly(plan: &plans::Model) -> i64 {
    if plan.interval == "yearly" {
        plan.price / 12
    } else {
        plan.price
    }
}

fn percent(part: usize, whole: usize) -> usize {
    (part * 100).checked_div(whole).unwrap_or(0)
}

async fn overview(card: DashboardCardContext) -> Result<Value, String> {
    let db = &card.app.db;
    let today = Utc::now().date_naive();
    let plans = plans::Entity::find()
        .order_by_asc(plans::Column::Id)
        .all(db)
        .await
        .map_err(fail)?;
    let subs = subscriptions::Entity::find().all(db).await.map_err(fail)?;
    let price: HashMap<i32, i64> = plans.iter().map(|p| (p.id as i32, monthly(p))).collect();
    let worth = |s: &subscriptions::Model| price.get(&(s.plan_id as i32)).copied().unwrap_or(0);
    let paying = |s: &&subscriptions::Model| s.status == "active" || s.status == "past_due";
    let mrr: i64 = subs.iter().filter(paying).map(worth).sum();

    // What paid at the end of each of the last twelve months.
    let first = NaiveDate::from_ymd_opt(today.year(), today.month(), 1).ok_or("no such day")?;
    let history: Vec<Value> = (0..12)
        .rev()
        .filter_map(|ago| {
            let month = first.checked_sub_months(Months::new(ago))?;
            let end = month
                .checked_add_months(Months::new(1))?
                .min(today + Duration::days(1));
            let sum: i64 = subs
                .iter()
                .filter(|s| {
                    s.status != "trialing"
                        && s.created_at.date_naive() < end
                        && s.canceled_on.is_none_or(|day| day >= end)
                })
                .map(worth)
                .sum();
            Some(json!([month.format("%m/%Y").to_string(), sum]))
        })
        .collect();

    let status = |name: &str| subs.iter().filter(|s| s.status == name).count();
    let events = subscription_events::Entity::find()
        .all(db)
        .await
        .map_err(fail)?;
    let won = events.iter().filter(|e| e.event == "converted").count();
    let failed = saas_payments::Entity::find()
        .all(db)
        .await
        .map_err(fail)?
        .iter()
        .filter(|p| p.status == "failed")
        .count();
    let since = Utc::now() - Duration::days(30);
    let cutoff = since.date_naive();
    // What the records say held thirty days ago.
    let existed = subs.iter().filter(|s| s.created_at <= since).count();
    let gone = subs
        .iter()
        .filter(|s| s.canceled_on.is_some_and(|d| d <= cutoff))
        .count();
    let active_before = subs
        .iter()
        .filter(|s| s.created_at <= since)
        .filter(|s| s.status == "active" || s.canceled_on.is_some_and(|d| d > cutoff))
        .count();

    let names: HashMap<i64, String> = accounts::Entity::find()
        .all(db)
        .await
        .map_err(fail)?
        .into_iter()
        .map(|a| (a.id, a.name))
        .collect();
    let mut risk: Vec<(i64, Value)> = subs
        .iter()
        .filter(|s| {
            s.status == "past_due"
                || (s.status == "trialing"
                    && s.trial_ends_on
                        .is_some_and(|d| d >= today && d <= today + Duration::days(7)))
        })
        .map(|s| {
            (
                worth(s),
                json!({
                    "id": s.id, "account": names.get(&{ s.account_id }),
                    "status": s.status, "worth": worth(s),
                }),
            )
        })
        .collect();
    risk.sort_by_key(|r| std::cmp::Reverse(r.0));

    let recent: Vec<Value> = subscription_events::Entity::find()
        .order_by_desc(subscription_events::Column::CreatedAt)
        .order_by_desc(subscription_events::Column::Id)
        .limit(6)
        .all(db)
        .await
        .map_err(fail)?
        .iter()
        .map(|e| {
            let account = subs
                .iter()
                .find(|s| s.id == e.subscription_id)
                .and_then(|s| names.get(&{ s.account_id }));
            json!({
                "id": e.subscription_id, "account": account,
                "event": e.event, "at": e.created_at,
            })
        })
        .collect();

    let mix: Vec<Value> = plans
        .iter()
        .map(|p| {
            let on = subs.iter().filter(paying).filter(|s| s.plan_id == p.id);
            let count = on.count() as i64;
            json!({ "name": p.name, "count": count, "mrr": count * monthly(p) })
        })
        .collect();

    Ok(json!({
        "mrr": mrr,
        "arr": mrr * 12,
        "history": history,
        "active": status("active"),
        "trialing": status("trialing"),
        "past_due": status("past_due"),
        "canceled": status("canceled"),
        "expired": status("expired"),
        "churn": percent(status("canceled"), subs.len()),
        "conversion": percent(won, won + status("trialing")),
        "new": subs.iter().filter(|s| s.created_at > since).count(),
        "new_before": subs
            .iter()
            .filter(|s| s.created_at <= since && s.created_at > since - Duration::days(30))
            .count(),
        "active_before": active_before,
        "churn_before": percent(gone, existed),
        "failed": failed,
        "mix": mix,
        "risk": risk.into_iter().take(6).map(|r| r.1).collect::<Vec<_>>(),
        "recent": recent,
    }))
}

pub fn cards(panel: ActiveAdmin) -> ActiveAdmin {
    panel.card(
        Card::custom("overview", "Overview", |card| async move {
            overview(card).await
        })
        .component("saas-board")
        .size(4, 1)
        .display_header(false),
    )
}
