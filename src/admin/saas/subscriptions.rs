use super::billing::*;
use super::invoicing;
use super::PATH;
use crate::admin::kit::{self, flow, open, step, Access, Done, Step};
use crate::models::_entities::{plans, subscriptions};
use activeadmin::{CustomAction, Field, Id, Resource, Tone};
use chrono::{Duration, NaiveDate, Utc};
use sea_orm::{
    ColumnTrait, Condition, DatabaseTransaction, EntityTrait, QueryOrder, TransactionTrait,
};

pub(super) fn today() -> NaiveDate {
    Utc::now().date_naive()
}

/// Writes what happened to a subscription.
pub(super) async fn note(
    txn: &DatabaseTransaction,
    id: i64,
    event: &str,
    detail: &str,
) -> Result<(), String> {
    kit::insert(
        txn,
        "subscription_events",
        vec![
            ("subscription_id", id.into()),
            ("event", event.into()),
            ("detail", detail.into()),
        ],
    )
    .await
    .map(|_| ())
}

/// Moves to the next plan up or down in price.
pub(super) async fn change_plan(
    txn: &DatabaseTransaction,
    id: i64,
    up: bool,
) -> Result<String, String> {
    let status: String = kit::get(txn, "subscriptions", id, "status").await?;
    if status == "canceled" || status == "expired" {
        return Err(format!("#{id} is {status}"));
    }
    let plan: i64 = kit::get(txn, "subscriptions", id, "plan_id").await?;
    let all = plans::Entity::find()
        .order_by_asc(plans::Column::Price)
        .all(txn)
        .await
        .map_err(|e| e.to_string())?;
    let at = all
        .iter()
        .position(|p| p.id == plan)
        .ok_or("no such plan")?;
    let next = if up {
        all[at + 1..].iter().find(|p| p.active)
    } else {
        all[..at].iter().rev().find(|p| p.active)
    };
    let next = next.ok_or_else(|| format!("#{id} has no plan to move to"))?;
    kit::update(txn, "subscriptions", id, vec![("plan_id", next.id.into())]).await?;
    let event = if up { "upgraded" } else { "downgraded" };
    let detail = format!("{} to {}", all[at].name, next.name);
    let difference = invoicing::prorate(txn, id, &all[at], next).await?;
    let detail = match difference {
        0 => detail,
        up if up > 0 => format!("{detail}, invoiced {up}"),
        down => format!("{detail}, credited {}", -down),
    };
    note(txn, id, event, &detail).await?;
    Ok(detail)
}

pub(super) fn plan_button(key: &'static str, label: &'static str, up: bool) -> CustomAction {
    CustomAction::with_context(key, label, move |run| async move {
        let txn = run.ctx.db.begin().await.map_err(|e| e.to_string())?;
        let mut moved = Vec::new();
        for id in run.ids.iter().copied().filter_map(Id::as_i64) {
            moved.push(change_plan(&txn, id, up).await?);
        }
        txn.commit().await.map_err(|e| e.to_string())?;
        Ok(moved.join(", "))
    })
    .confirm()
}

pub(super) fn canceled(txn: &DatabaseTransaction, id: i64, was: String) -> Done<'_> {
    Box::pin(async move {
        kit::update(
            txn,
            "subscriptions",
            id,
            vec![("canceled_on", today().into())],
        )
        .await?;
        note(txn, id, "canceled", &was).await
    })
}

pub(super) fn reactivated(txn: &DatabaseTransaction, id: i64, was: String) -> Done<'_> {
    Box::pin(async move {
        let renews = today() + Duration::days(30);
        kit::update(
            txn,
            "subscriptions",
            id,
            vec![
                (
                    "canceled_on",
                    sea_orm::sea_query::Expr::value(Option::<NaiveDate>::None),
                ),
                ("renews_on", renews.into()),
            ],
        )
        .await?;
        note(txn, id, "reactivated", &was).await
    })
}

pub(super) fn converted(txn: &DatabaseTransaction, id: i64, _was: String) -> Done<'_> {
    Box::pin(async move { note(txn, id, "converted", "trial to paid").await })
}

pub(super) const SUBSCRIPTION_STEPS: &[Step] = &[
    step("activate", "Convert trial", &["trialing"], "active").then(converted),
    step(
        "cancel",
        "Cancel",
        &["trialing", "active", "past_due"],
        "canceled",
    )
    .then(canceled),
    step(
        "reactivate",
        "Reactivate",
        &["canceled", "expired"],
        "active",
    )
    .then(reactivated),
    step("expire", "Expire", &["trialing", "past_due"], "expired"),
];

pub(super) const STATUS: &[kit::Choice] = &[
    ("trialing", "Trialing", Tone::Info),
    ("active", "Active", Tone::Success),
    ("past_due", "Past due", Tone::Warning),
    ("canceled", "Cancelled", Tone::Danger),
    ("expired", "Expired", Tone::Neutral),
];

pub(super) fn subscription_resource() -> Resource {
    let resource = table!(subscriptions, "subscriptions", "Subscriptions")
        .field(kit::link("account_id", "accounts", "name"))
        .field(kit::link("plan_id", "plans", "name"))
        .field(kit::status(STATUS).component("subscription-state"))
        .field(
            Field::date("trial_ends_on")
                .sortable()
                .component("trial-clock"),
        )
        .field(Field::date("renews_on").sortable())
        .field(Field::date("canceled_on").label("Cancelled on").readonly())
        .field(kit::vnd("credit").readonly())
        .has_many("saas_invoices", "subscription_id")
        .has_many("subscription_events", "subscription_id")
        .before_save(|mut form| async move {
            if form.is_new() {
                let ends = (today() + Duration::days(14)).to_string();
                form.set("status", "trialing");
                form.set("trial_ends_on", ends);
            }
            Ok(form)
        })
        .scope("expiring", "Expiring within 7 days", || {
            let soon = today() + Duration::days(7);
            Condition::any()
                .add(
                    Condition::all()
                        .add(subscriptions::Column::Status.eq("trialing"))
                        .add(subscriptions::Column::TrialEndsOn.lte(soon)),
                )
                .add(
                    Condition::all()
                        .add(subscriptions::Column::Status.eq("active"))
                        .add(subscriptions::Column::RenewsOn.lte(soon)),
                )
        })
        .scope("past_due", "Payment failed", || {
            Condition::all().add(subscriptions::Column::Status.eq("past_due"))
        })
        .count_scopes()
        .exportable()
        .action(plan_button("upgrade", "Upgrade", true))
        .action(plan_button("downgrade", "Downgrade", false))
        .action(
            CustomAction::with_input("extend", "Extend trial", |ctx, ids, input| async move {
                let days = input["days"].as_i64().unwrap_or(0);
                let txn = ctx.db.begin().await.map_err(|e| e.to_string())?;
                for id in ids.iter().copied().filter_map(Id::as_i64) {
                    let status: String = kit::get(&txn, "subscriptions", id, "status").await?;
                    if status != "trialing" {
                        return Err(format!("#{id} is {status}, not trialing"));
                    }
                    let ends: NaiveDate =
                        kit::get(&txn, "subscriptions", id, "trial_ends_on").await?;
                    let ends = ends + Duration::days(days);
                    kit::update(
                        &txn,
                        "subscriptions",
                        id,
                        vec![("trial_ends_on", ends.into())],
                    )
                    .await?;
                    note(&txn, id, "trial_extended", &format!("{days} days")).await?;
                }
                txn.commit().await.map_err(|e| e.to_string())?;
                Ok(format!("Extended by {days} days"))
            })
            .field(Field::number("days").min(1).max(90).required()),
        )
        .action(
            CustomAction::new("invoice", "Create invoice", |ctx, ids| async move {
                let txn = ctx.db.begin().await.map_err(|e| e.to_string())?;
                for id in ids.iter().copied().filter_map(Id::as_i64) {
                    invoicing::bill(&txn, id).await?;
                }
                txn.commit().await.map_err(|e| e.to_string())?;
                Ok("Invoiced".into())
            })
            .confirm(),
        );
    open(
        flow(resource, PATH, "subscriptions", SUBSCRIPTION_STEPS),
        "Billing",
        "arrow-path",
        Access::Work,
    )
}

pub(super) fn events() -> Resource {
    let resource = table!(
        subscription_events,
        "subscription_events",
        "Subscription history"
    )
    .field(Field::belongs_to("subscription_id", "subscriptions", "id"))
    .field(Field::text("event").filterable())
    .field(Field::text("detail"))
    .field(Field::datetime("created_at").readonly().sortable());
    read_only(resource, "Billing", "clock")
}
