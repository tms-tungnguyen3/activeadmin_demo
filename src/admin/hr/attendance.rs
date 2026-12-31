use crate::admin::kit::{self, open, Access};
use crate::models::_entities::{attendances, leave_requests};
use activeadmin::{CustomAction, Field, Id, Resource};
use chrono::{DateTime, NaiveDate, Utc};
use sea_orm::{ColumnTrait, DatabaseTransaction, EntityTrait, QueryFilter, TransactionTrait};

pub(super) fn today() -> NaiveDate {
    Utc::now().date_naive()
}

pub(super) async fn check_in(txn: &DatabaseTransaction, employee: i64) -> Result<(), String> {
    let found = attendances::Entity::find()
        .filter(attendances::Column::EmployeeId.eq(employee))
        .filter(attendances::Column::Day.eq(today()))
        .one(txn)
        .await
        .map_err(|e| e.to_string())?;
    if found.is_some() {
        return Err(format!("#{employee} already checked in today"));
    }
    let away = leave_requests::Entity::find()
        .filter(leave_requests::Column::EmployeeId.eq(employee))
        .filter(leave_requests::Column::Status.eq("approved"))
        .filter(leave_requests::Column::StartsOn.lte(today()))
        .filter(leave_requests::Column::EndsOn.gte(today()))
        .one(txn)
        .await
        .map_err(|e| e.to_string())?;
    if away.is_some() {
        return Err(format!("#{employee} is on approved leave today"));
    }
    let now = Utc::now().fixed_offset();
    kit::insert(
        txn,
        "attendances",
        vec![
            ("employee_id", employee.into()),
            ("day", today().into()),
            ("check_in", now.into()),
        ],
    )
    .await
    .map(|_| ())
}

pub(super) async fn check_out(txn: &DatabaseTransaction, employee: i64) -> Result<(), String> {
    let row = attendances::Entity::find()
        .filter(attendances::Column::EmployeeId.eq(employee))
        .filter(attendances::Column::Day.eq(today()))
        .filter(attendances::Column::CheckOut.is_null())
        .one(txn)
        .await
        .map_err(|e| e.to_string())?
        .ok_or_else(|| format!("#{employee} is not checked in"))?;
    let now = Utc::now().fixed_offset();
    let minutes = (now - row.check_in).num_minutes();
    kit::update(
        txn,
        "attendances",
        row.id,
        vec![("check_out", now.into()), ("minutes", minutes.into())],
    )
    .await
    .map(|_| ())
}

pub(super) fn clock(key: &'static str, label: &'static str, arriving: bool) -> CustomAction {
    CustomAction::new(key, label, move |ctx, ids| async move {
        let txn = ctx.db.begin().await.map_err(|e| e.to_string())?;
        for id in ids.iter().copied().filter_map(Id::as_i64) {
            if arriving {
                check_in(&txn, id).await?;
            } else {
                check_out(&txn, id).await?;
            }
        }
        txn.commit().await.map_err(|e| e.to_string())?;
        Ok(label.to_string())
    })
    .confirm()
}

pub(super) fn schedules() -> Resource {
    let resource = table!(work_schedules, "work_schedules", "Work schedules")
        .title("name")
        .field(kit::name("name").required())
        .field(Field::text("starts_at").required())
        .field(Field::text("ends_at").required());
    open(resource, "Time", "clock", Access::Setup)
}

pub(super) fn attendance_resource() -> Resource {
    let resource = table!(attendances, "attendances", "Attendance")
        .field(kit::link("employee_id", "employees", "name"))
        .field(Field::date("day").sortable().filterable())
        .field(Field::datetime("check_in"))
        .field(Field::datetime("check_out").optional())
        .field(Field::number("minutes").readonly().sortable())
        .before_save(|mut form| async move {
            let time = |key: &str| {
                form.values
                    .get(key)
                    .or_else(|| form.before.as_ref().and_then(|b| b.get(key)))
                    .and_then(|v| v.as_str())
                    .and_then(|v| DateTime::parse_from_rfc3339(v).ok())
            };
            let minutes = match (time("check_in"), time("check_out")) {
                (Some(from), Some(to)) if to < from => {
                    return Err("Check out is before check in".into())
                }
                (Some(from), Some(to)) => (to - from).num_minutes(),
                _ => 0,
            };
            form.set("minutes", minutes);
            Ok(form)
        })
        .calendar("day", None)
        .exportable();
    open(resource, "Time", "calendar-days", Access::Work)
}
