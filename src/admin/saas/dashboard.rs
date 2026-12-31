use crate::admin::kit::{self, count_card, share_card};
use crate::models::_entities::{plans, subscriptions};
use activeadmin::{ActiveAdmin, Card};
use chrono::{Duration, Utc};
use sea_orm::EntityTrait;

/// Monthly recurring revenue of the subscriptions that pay.
pub(super) async fn mrr(db: &sea_orm::DatabaseConnection) -> Result<i64, String> {
    let fail = |e: sea_orm::DbErr| e.to_string();
    let all = plans::Entity::find().all(db).await.map_err(fail)?;
    let subscriptions = subscriptions::Entity::find().all(db).await.map_err(fail)?;
    Ok(subscriptions
        .iter()
        .filter(|s| s.status == "active" || s.status == "past_due")
        .filter_map(|s| all.iter().find(|p| p.id == s.plan_id))
        .map(|p| {
            if p.interval == "yearly" {
                p.price / 12
            } else {
                p.price
            }
        })
        .sum())
}

pub(super) fn percent(part: i64, whole: i64) -> i64 {
    (part * 100).checked_div(whole).unwrap_or(0)
}

pub(super) fn money_card(key: &str, label: &str, months: i64) -> Card {
    Card::value(key, label, move |ctx| async move {
        Ok(mrr(&ctx.db).await? * months)
    })
    .format(activeadmin::MetricFormat::Compact)
    .suffix(" ₫")
}

pub(super) fn cards(panel: ActiveAdmin) -> ActiveAdmin {
    panel
        .card(money_card("mrr", "MRR", 1))
        .card(money_card("arr", "ARR", 12))
        .card(count_card(
            "active",
            "Active subscriptions",
            "subscriptions",
            Some(("status", "active")),
        ))
        .card(
            Card::value("churn", "Churn", |ctx| async move {
                let gone =
                    kit::count(&ctx.db, "subscriptions", &[("status", "canceled".into())]).await?;
                let all = kit::count(&ctx.db, "subscriptions", &[]).await?;
                Ok(percent(gone, all))
            })
            .suffix("%"),
        )
        .card(Card::value("new", "New in 30 days", |ctx| async move {
            let since = Utc::now() - Duration::days(30);
            let rows = subscriptions::Entity::find()
                .all(&ctx.db)
                .await
                .map_err(|e| e.to_string())?;
            Ok(rows.iter().filter(|s| s.created_at > since).count() as i64)
        }))
        .card(
            Card::value("conversion", "Trial conversion", |ctx| async move {
                let won = kit::count(
                    &ctx.db,
                    "subscription_events",
                    &[("event", "converted".into())],
                )
                .await?;
                let open =
                    kit::count(&ctx.db, "subscriptions", &[("status", "trialing".into())]).await?;
                Ok(percent(won, won + open))
            })
            .suffix("%"),
        )
        .card(count_card(
            "failed",
            "Failed payments",
            "saas_payments",
            Some(("status", "failed")),
        ))
        .card(share_card(
            "by_status",
            "Subscriptions by status",
            "subscriptions",
            "status",
        ))
}
