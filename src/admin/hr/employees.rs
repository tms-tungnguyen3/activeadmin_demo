use super::attendance::*;
use super::PATH;
use crate::admin::kit::Done;
use crate::admin::kit::{self, flow, is_admin, open, step, Access};
use crate::models::_entities::contracts;
use activeadmin::{CustomAction, Field, Id, Nested, Resource, Tone};
use chrono::{Duration, NaiveDate};
use sea_orm::DatabaseTransaction;
use sea_orm::{ColumnTrait, Condition, TransactionTrait};

pub(super) fn employee_resource() -> Resource {
    let resource = table!(employees, "employees", "Employees")
        .title("name")
        .field(Field::file("photo").accept(&["image/*"]))
        .field(kit::name("name").required())
        .field(Field::email("email").unique().searchable().required())
        .panel(
            "Job",
            [
                kit::link("department_id", "departments", "name"),
                kit::link("position_id", "positions", "title"),
                Field::belongs_to("schedule_id", "work_schedules", "name"),
                Field::date("hired_on").sortable(),
                kit::pick(
                    "status",
                    &[
                        ("active", "Active", Tone::Success),
                        ("on_leave", "On leave", Tone::Warning),
                        ("left", "Left", Tone::Neutral),
                    ],
                )
                .default("active"),
            ],
        )
        .panel(
            "Pay and leave",
            [
                kit::vnd("salary").visible_if(is_admin),
                Field::number("leave_days")
                    .min(0)
                    .default(12)
                    .component("leave-ring"),
            ],
        )
        .view_type("directory")
        .default_view_type("directory")
        .avatar("photo")
        .record_images_on_index()
        .has_many("contracts", "employee_id")
        .nested(Nested::on_form())
        .has_many("leave_requests", "employee_id")
        .has_many("attendances", "employee_id")
        .has_many("employee_documents", "employee_id")
        .versions(10)
        .exportable()
        .action(clock("check_in", "Check in", true))
        .action(clock("check_out", "Check out", false))
        .action(payroll_button());
    open(resource, "Organization", "users", Access::Work)
}

/// One payroll row per employee for the month, from their salary.
pub(super) fn payroll_button() -> CustomAction {
    CustomAction::with_context("payroll", "Generate payroll", |run| async move {
        let (ctx, ids, input) = (run.ctx, run.ids, run.input);
        // Pay is for admins.
        if !is_admin(ctx.clone(), run.user_pid).await {
            return Err("Only admins run payroll".into());
        }
        let month = input["month"].as_str().unwrap_or_default().to_string();
        if NaiveDate::parse_from_str(&format!("{month}-01"), "%Y-%m-%d").is_err() {
            return Err("Month must look like 2026-12".into());
        }
        let txn = ctx.db.begin().await.map_err(|e| e.to_string())?;
        let mut made = 0;
        for id in ids.iter().copied().filter_map(Id::as_i64) {
            let has = kit::count(
                &txn,
                "payrolls",
                &[("employee_id", id.into()), ("month", month.clone().into())],
            )
            .await?;
            if has > 0 {
                continue;
            }
            let base: i64 = kit::get(&txn, "employees", id, "salary").await?;
            let deduction = super::pay::absence(&txn, id, &month, base).await?;
            kit::insert(
                &txn,
                "payrolls",
                vec![
                    ("employee_id", id.into()),
                    ("month", month.clone().into()),
                    ("base", base.into()),
                    ("deduction", deduction.into()),
                    ("net", (base - deduction).into()),
                ],
            )
            .await?;
            made += 1;
        }
        txn.commit().await.map_err(|e| e.to_string())?;
        Ok(format!("{made} payroll rows for {month}"))
    })
    .field(Field::text("month").help("YYYY-MM").required())
}

/// One contract in force per employee.
pub(super) fn only_one(txn: &DatabaseTransaction, id: i64, _was: String) -> Done<'_> {
    Box::pin(async move {
        let employee: i64 = kit::get(txn, "contracts", id, "employee_id").await?;
        let active = kit::count(
            txn,
            "contracts",
            &[
                ("employee_id", employee.into()),
                ("status", "active".into()),
            ],
        )
        .await?;
        // This one is already counted.
        if active > 1 {
            return Err("This employee already has a contract in force".into());
        }
        Ok(())
    })
}

pub(super) fn contract_resource() -> Resource {
    let resource = table!(contracts, "contracts", "Contracts")
        .field(kit::link("employee_id", "employees", "name"))
        .field(kit::pick(
            "kind",
            &[
                ("probation", "Probation", Tone::Warning),
                ("fixed", "Fixed term", Tone::Info),
                ("permanent", "Permanent", Tone::Success),
            ],
        ))
        .field(kit::status(&[
            ("draft", "Draft", Tone::Neutral),
            ("active", "Active", Tone::Success),
            ("expired", "Expired", Tone::Warning),
            ("terminated", "Terminated", Tone::Danger),
        ]))
        .field(Field::date("starts_on").sortable())
        .field(Field::date("ends_on").sortable())
        .before_save(|mut form| async move {
            if form.is_new() {
                form.set("status", "draft");
            }
            Ok(form)
        })
        .scope("ending", "Ending within 30 days", || {
            Condition::all()
                .add(contracts::Column::Status.eq("active"))
                .add(contracts::Column::EndsOn.lte(today() + Duration::days(30)))
        })
        .count_scopes();
    let resource = flow(
        resource,
        PATH,
        "contracts",
        &[
            step("activate", "Activate", &["draft"], "active").then(only_one),
            step("expire", "Expire", &["active"], "expired"),
            step("terminate", "Terminate", &["active"], "terminated"),
        ],
    );
    open(resource, "Organization", "document-text", Access::Work)
}
