//! The data of the revenue screen.

use activeadmin::Context;
use activeadmin::{ActiveAdmin, Page};
use chrono::{Duration, Utc};
use sea_orm::{EntityTrait, QueryOrder};
use serde_json::{json, Value};

use crate::models::_entities::{accounts, plan_features, plans, subscriptions};

fn fail(error: sea_orm::DbErr) -> String {
    error.to_string()
}

fn monthly(plan: &plans::Model) -> i64 {
    if plan.interval == "yearly" {
        plan.price / 12
    } else {
        plan.price
    }
}

async fn revenue(ctx: Context) -> Result<Value, String> {
    let all = plans::Entity::find()
        .order_by_asc(plans::Column::Id)
        .all(&ctx.db)
        .await
        .map_err(fail)?;
    let features = plan_features::Entity::find()
        .all(&ctx.db)
        .await
        .map_err(fail)?;
    let subscriptions = subscriptions::Entity::find()
        .all(&ctx.db)
        .await
        .map_err(fail)?;
    let names = accounts::Entity::find().all(&ctx.db).await.map_err(fail)?;
    let cards: Vec<Value> = all
        .iter()
        .map(|plan| {
            let paying = subscriptions
                .iter()
                .filter(|s| {
                    s.plan_id == plan.id && (s.status == "active" || s.status == "past_due")
                })
                .count() as i64;
            json!({
                "name": plan.name,
                "price": plan.price,
                "interval": plan.interval,
                "subscribers": paying,
                "mrr": paying * monthly(plan),
                "features": features
                    .iter()
                    .filter(|f| f.plan_id == plan.id)
                    .map(|f| json!({ "name": f.name, "limit": f.limit_value }))
                    .collect::<Vec<_>>(),
            })
        })
        .collect();
    let soon = Utc::now().date_naive() + Duration::days(7);
    let today = Utc::now().date_naive();
    let risk: Vec<Value> = subscriptions
        .iter()
        .filter(|s| {
            s.status == "past_due"
                || (s.status == "trialing"
                    && s.trial_ends_on
                        .is_some_and(|day| day >= today && day <= soon))
        })
        .filter_map(|s| {
            let plan = all.iter().find(|p| p.id == s.plan_id)?;
            let account = names.iter().find(|a| a.id == s.account_id)?;
            Some(json!({
                "id": s.id,
                "account": account.name,
                "plan": plan.name,
                "status": s.status,
                "ends": s.trial_ends_on,
                "worth": monthly(plan),
            }))
        })
        .collect();
    Ok(json!({ "plans": cards, "risk": risk }))
}

pub fn pages(panel: ActiveAdmin) -> ActiveAdmin {
    panel.page(
        Page::new("revenue", "Revenue")
            .group("Billing")
            .icon("heroicon:presentation-chart-line")
            .load(|request| revenue(request.ctx)),
    )
}
