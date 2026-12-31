use super::curriculum::*;
use super::PATH;
use crate::admin::kit::{self, flow, open, step, Access};
use activeadmin::{CustomAction, Field, Id, Resource, Tone};
use chrono::Utc;
use sea_orm::TransactionTrait;

pub(super) fn exams() -> Resource {
    let resource = table!(exams, "exams", "Exams")
        .title("title")
        .field(kit::link("class_id", "classes", "name"))
        .field(kit::name("title").required())
        .field(Field::date("held_on").sortable().required());
    open(resource, "Results", "pencil-square", Access::Work)
}

/// Writes a certificate for a published pass.
pub(super) fn certify() -> CustomAction {
    CustomAction::new("certify", "Generate certificate", |ctx, ids| async move {
        let txn = ctx.db.begin().await.map_err(fail)?;
        for id in ids.iter().copied().filter_map(Id::as_i64) {
            let status: String = kit::get(&txn, "grades", id, "status").await?;
            let total: i64 = kit::get(&txn, "grades", id, "total").await?;
            if status != "published" || total < 50 {
                return Err(format!("#{id}: needs a published grade of 50 or more"));
            }
            let enrollment: i64 = kit::get(&txn, "grades", id, "enrollment_id").await?;
            // At least four lessons in five attended; late counts as there.
            let seat = ("enrollment_id", enrollment.into());
            let held = kit::count(&txn, "attendance_records", std::slice::from_ref(&seat)).await?;
            let absent = kit::count(
                &txn,
                "attendance_records",
                &[seat, ("status", "absent".into())],
            )
            .await?;
            if held == 0 || (held - absent) * 100 < held * 80 {
                return Err(format!("#{id}: needs 80% attendance"));
            }
            let has = kit::count(
                &txn,
                "certificates",
                &[("enrollment_id", enrollment.into())],
            )
            .await?;
            if has == 0 {
                kit::insert(
                    &txn,
                    "certificates",
                    vec![
                        ("enrollment_id", enrollment.into()),
                        ("number", format!("CERT-{enrollment:06}").into()),
                        ("issued_on", Utc::now().date_naive().into()),
                    ],
                )
                .await?;
            }
        }
        txn.commit().await.map_err(fail)?;
        Ok("Certificates ready".into())
    })
    .confirm()
}

pub(super) fn grades_resource() -> Resource {
    let score = |key: &str| Field::number(key).min(0).max(100).default(0).sortable();
    let resource = table!(grades, "grades", "Grades")
        .field(Field::belongs_to("enrollment_id", "enrollments", "id").readonly())
        .field(score("assignment"))
        .field(score("midterm"))
        .field(score("final_score"))
        .field(score("total").readonly().component("score"))
        .field(kit::status(&[
            ("draft", "Draft", Tone::Warning),
            ("published", "Published", Tone::Success),
        ]))
        .before_save(|mut form| async move {
            if form
                .before
                .as_ref()
                .is_some_and(|b| b["status"] == "published")
            {
                return Err("Published grades can't change".into());
            }
            let mark = |key: &str| {
                form.values
                    .get(key)
                    .or_else(|| form.before.as_ref().and_then(|b| b.get(key)))
                    .and_then(|v| v.as_i64().or_else(|| v.as_str()?.parse().ok()))
                    .unwrap_or(0)
            };
            // Assignment 20%, midterm 30%, final 50%.
            let total =
                (mark("assignment") * 20 + mark("midterm") * 30 + mark("final_score") * 50 + 50)
                    / 100;
            form.set("total", total);
            Ok(form)
        })
        .exportable()
        .action(certify());
    let resource = flow(
        resource,
        PATH,
        "grades",
        &[step("publish", "Publish grades", &["draft"], "published")],
    );
    open(resource, "Results", "chart-bar", Access::Amend)
}

pub(super) fn certificates() -> Resource {
    let resource = table!(certificates, "certificates", "Certificates")
        .title("number")
        .field(Field::text("number").readonly().searchable())
        .field(Field::belongs_to("enrollment_id", "enrollments", "id").readonly())
        .field(Field::date("issued_on").readonly().sortable())
        .group("Results")
        .icon("heroicon:trophy")
        // Made by the "Generate certificate" button only.
        .authorize(|ctx, pid, action| async move {
            action == activeadmin::Action::Read && crate::admin::role(&ctx, &pid).await.is_some()
        });
    resource
}
