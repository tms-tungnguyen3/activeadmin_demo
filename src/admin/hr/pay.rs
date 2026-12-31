use super::holidays::working_days;
use super::PATH;
use crate::admin::kit::{self, flow, open, step, Access};
use crate::models::_entities::{attendances, leave_requests};
use activeadmin::{Field, Resource, Tone};
use chrono::{Months, NaiveDate, Utc};
use sea_orm::{ColumnTrait, DatabaseTransaction, EntityTrait, QueryFilter};

pub(super) fn payroll_resource() -> Resource {
    let resource = table!(payrolls, "payrolls", "Payroll")
        .field(kit::link("employee_id", "employees", "name"))
        .field(Field::text("month").filterable().sortable())
        .field(kit::vnd("base"))
        .field(kit::vnd("allowance").default(0))
        .field(kit::vnd("deduction").default(0))
        .field(kit::vnd("net").readonly())
        .field(kit::status(&[
            ("draft", "Draft", Tone::Warning),
            ("paid", "Paid", Tone::Success),
        ]))
        .before_save(|mut form| async move {
            let amount = |key: &str| {
                form.values
                    .get(key)
                    .or_else(|| form.before.as_ref().and_then(|b| b.get(key)))
                    .and_then(|v| v.as_i64().or_else(|| v.as_str()?.parse().ok()))
                    .unwrap_or(0)
            };
            let net = amount("base") + amount("allowance") - amount("deduction");
            form.set("net", net);
            if form.is_new() {
                form.set("status", "draft");
            }
            Ok(form)
        })
        .exportable();
    let resource = flow(
        resource,
        PATH,
        "payrolls",
        &[step("pay", "Mark as paid", &["draft"], "paid")],
    );
    open(resource, "Pay", "banknotes", Access::Private)
}

pub(super) fn reviews() -> Resource {
    let resource = table!(
        performance_reviews,
        "performance_reviews",
        "Performance reviews"
    )
    .field(kit::link("employee_id", "employees", "name"))
    .field(Field::text("period").filterable())
    .field(Field::stars("score"))
    .field(Field::textarea("comment"));
    open(resource, "Pay", "star", Access::Private)
}

/// Pay withheld for working days of unpaid leave, and for those up to
/// yesterday with neither attendance nor approved leave.
pub(super) async fn absence(
    txn: &DatabaseTransaction,
    employee: i64,
    month: &str,
    salary: i64,
) -> Result<i64, String> {
    let fail = |e: sea_orm::DbErr| e.to_string();
    let first =
        NaiveDate::parse_from_str(&format!("{month}-01"), "%Y-%m-%d").map_err(|e| e.to_string())?;
    let next = first
        .checked_add_months(Months::new(1))
        .ok_or("no such month")?;
    let hired: NaiveDate = kit::get(txn, "employees", employee, "hired_on").await?;
    let last = next.pred_opt().ok_or("no such month")?;
    let working = working_days(txn, first, last).await?;
    let came = attendances::Entity::find()
        .filter(attendances::Column::EmployeeId.eq(employee))
        .filter(attendances::Column::Day.gte(first))
        .filter(attendances::Column::Day.lt(next))
        .all(txn)
        .await
        .map_err(fail)?;
    let leave = leave_requests::Entity::find()
        .filter(leave_requests::Column::EmployeeId.eq(employee))
        .filter(leave_requests::Column::Status.eq("approved"))
        .filter(leave_requests::Column::StartsOn.lt(next))
        .filter(leave_requests::Column::EndsOn.gte(first))
        .all(txn)
        .await
        .map_err(fail)?;
    let today = Utc::now().date_naive();
    let absent = working
        .iter()
        .filter(|d| **d >= hired)
        .filter(|d| {
            let unpaid = leave
                .iter()
                .any(|l| l.kind == "unpaid" && l.starts_on <= **d && **d <= l.ends_on);
            unpaid || **d < today
        })
        .filter(|d| !came.iter().any(|a| a.day == **d))
        .filter(|d| {
            !leave
                .iter()
                .any(|l| l.kind != "unpaid" && l.starts_on <= **d && **d <= l.ends_on)
        })
        .count() as i64;
    Ok((salary * absent)
        .checked_div(working.len() as i64)
        .unwrap_or(0))
}
