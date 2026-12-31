use super::holidays::working_days;
use super::PATH;
use crate::admin::kit::{self, flow, open, step, Access, Done};
use crate::models::_entities::leave_requests;
use activeadmin::{Field, Resource, Tone};
use chrono::NaiveDate;
use sea_orm::{ColumnTrait, Condition, DatabaseTransaction, EntityTrait, QueryFilter};

pub(super) const REVIEW: &[kit::Choice] = &[
    ("pending", "Pending", Tone::Warning),
    ("approved", "Approved", Tone::Success),
    ("rejected", "Rejected", Tone::Danger),
    ("canceled", "Cancelled", Tone::Neutral),
];

/// Takes the days off what the employee has left.
pub(super) fn approve(txn: &DatabaseTransaction, id: i64, _was: String) -> Done<'_> {
    Box::pin(async move {
        let days: i64 = kit::get(txn, "leave_requests", id, "days").await?;
        let employee: i64 = kit::get(txn, "leave_requests", id, "employee_id").await?;
        let asked = leave_requests::Entity::find_by_id(id)
            .one(txn)
            .await
            .map_err(|e| e.to_string())?
            .ok_or("not found")?;
        let overlaps = leave_requests::Entity::find()
            .filter(leave_requests::Column::Id.ne(id))
            .filter(leave_requests::Column::EmployeeId.eq(employee))
            .filter(leave_requests::Column::Status.eq("approved"))
            .filter(leave_requests::Column::StartsOn.lte(asked.ends_on))
            .filter(leave_requests::Column::EndsOn.gte(asked.starts_on))
            .one(txn)
            .await
            .map_err(|e| e.to_string())?;
        if overlaps.is_some() {
            return Err("This leave overlaps leave that is already approved".into());
        }
        let left: i64 = kit::get(txn, "employees", employee, "leave_days").await?;
        if asked.kind == "annual" && days > left {
            return Err(format!("only {left} days of leave left"));
        }
        if asked.kind == "annual" {
            let left = vec![("leave_days", (left - days).into())];
            kit::update(txn, "employees", employee, left).await?;
        }
        Ok(())
    })
}

/// Gives the days of an approved leave back.
pub(super) fn call_off(txn: &DatabaseTransaction, id: i64, _was: String) -> Done<'_> {
    Box::pin(async move {
        let kind: String = kit::get(txn, "leave_requests", id, "kind").await?;
        if kind != "annual" {
            return Ok(());
        }
        let days: i64 = kit::get(txn, "leave_requests", id, "days").await?;
        let employee: i64 = kit::get(txn, "leave_requests", id, "employee_id").await?;
        let left: i64 = kit::get(txn, "employees", employee, "leave_days").await?;
        let back = vec![("leave_days", (left + days).into())];
        kit::update(txn, "employees", employee, back).await?;
        Ok(())
    })
}

pub(super) fn leave_resource() -> Resource {
    let resource = table!(leave_requests, "leave_requests", "Leave requests")
        .field(kit::link("employee_id", "employees", "name"))
        .field(Field::date("starts_on").sortable().required())
        .field(Field::date("ends_on").required())
        .field(Field::number("days").readonly())
        .field(
            kit::pick(
                "kind",
                &[
                    ("annual", "Annual leave", Tone::Info),
                    ("unpaid", "Unpaid leave", Tone::Neutral),
                ],
            )
            .default("annual"),
        )
        .field(Field::text("reason"))
        .field(kit::status(REVIEW))
        .before_save(|mut form| async move {
            let date = |key: &str| {
                form.values
                    .get(key)
                    .or_else(|| form.before.as_ref().and_then(|b| b.get(key)))
                    .and_then(|v| v.as_str())
                    .and_then(|v| NaiveDate::parse_from_str(v, "%Y-%m-%d").ok())
            };
            let (from, to) = (date("starts_on"), date("ends_on"));
            let (Some(from), Some(to)) = (from, to) else {
                return Err("Choose both dates".into());
            };
            if to < from {
                return Err("The leave ends before it starts".into());
            }
            if form
                .before
                .as_ref()
                .is_some_and(|b| b["status"] != "pending")
            {
                return Err("Only a pending request can be edited".into());
            }
            let days = working_days(&form.ctx.db, from, to).await?.len() as i64;
            if days == 0 {
                return Err("The leave covers no working day".into());
            }
            form.set("days", days);
            if form.is_new() {
                form.set("status", "pending");
            }
            Ok(form)
        })
        .scope("pending", "Waiting", || {
            Condition::all().add(leave_requests::Column::Status.eq("pending"))
        })
        .count_scopes()
        .calendar("starts_on", Some("ends_on"))
        .exportable();
    let resource = flow(
        resource,
        PATH,
        "leave_requests",
        &[
            step("approve", "Approve", &["pending"], "approved").then(approve),
            step("reject", "Reject", &["pending"], "rejected"),
            step("call_off", "Cancel leave", &["approved"], "canceled").then(call_off),
        ],
    );
    open(resource, "Time", "paper-airplane", Access::Work)
}
