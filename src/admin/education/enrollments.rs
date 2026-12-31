use super::curriculum::*;
use super::PATH;
use crate::admin::kit::{self, flow, open, step, Access, Done};
use crate::models::_entities::{class_schedules, enrollments, tuition_payments};
use activeadmin::{Field, Resource, Tone};
use chrono::{Duration, Utc};
use sea_orm::{ColumnTrait, Condition, DatabaseTransaction, EntityTrait, QueryFilter};

/// A seat is held from approval on.
pub(super) const SEATED: [&str; 2] = ["approved", "enrolled"];

/// Refuses a full class, a second enrollment and an overlapping timetable.
pub(super) fn approve(txn: &DatabaseTransaction, id: i64, _was: String) -> Done<'_> {
    Box::pin(async move {
        let class: i64 = kit::get(txn, "enrollments", id, "class_id").await?;
        let student: i64 = kit::get(txn, "enrollments", id, "student_id").await?;
        let capacity: i64 = kit::get(txn, "classes", class, "capacity").await?;
        let others: Vec<_> = enrollments::Entity::find()
            .filter(enrollments::Column::Status.is_in(SEATED))
            .filter(enrollments::Column::Id.ne(id))
            .all(txn)
            .await
            .map_err(fail)?;
        if others.iter().filter(|e| e.class_id == class).count() as i64 >= capacity {
            return Err(format!("This class is full ({capacity} seats)"));
        }
        let taken: Vec<i64> = others
            .iter()
            .filter(|e| e.student_id == student)
            .map(|e| e.class_id)
            .collect();
        if taken.contains(&class) {
            return Err("This student is already in this class".into());
        }
        let times = class_schedules::Entity::find()
            .all(txn)
            .await
            .map_err(fail)?;
        let clash = times.iter().filter(|t| t.class_id == class).any(|new| {
            times.iter().any(|old| {
                taken.contains(&old.class_id)
                    && new.starts_at < old.ends_at
                    && old.starts_at < new.ends_at
            })
        });
        if clash {
            return Err("The timetable overlaps another class of this student".into());
        }
        Ok(())
    })
}

/// Opens the gradebook row and the tuition bill.
pub(super) fn enroll(txn: &DatabaseTransaction, id: i64, _was: String) -> Done<'_> {
    Box::pin(async move {
        let class: i64 = kit::get(txn, "enrollments", id, "class_id").await?;
        let course: i64 = kit::get(txn, "classes", class, "course_id").await?;
        let fee: i64 = kit::get(txn, "courses", course, "fee").await?;
        let due = Utc::now().date_naive() + Duration::days(30);
        kit::insert(txn, "grades", vec![("enrollment_id", id.into())]).await?;
        kit::insert(
            txn,
            "tuition_payments",
            vec![
                ("enrollment_id", id.into()),
                ("amount", fee.into()),
                ("due_on", due.into()),
            ],
        )
        .await
        .map(|_| ())
    })
}

/// Frees the seat and drops the bills not yet paid.
pub(super) fn withdraw(txn: &DatabaseTransaction, id: i64, _was: String) -> Done<'_> {
    Box::pin(async move {
        tuition_payments::Entity::update_many()
            .col_expr(
                tuition_payments::Column::Status,
                sea_orm::sea_query::Expr::value("canceled"),
            )
            .filter(tuition_payments::Column::EnrollmentId.eq(id))
            .filter(tuition_payments::Column::Status.is_in(["unpaid", "overdue"]))
            .exec(txn)
            .await
            .map(|_| ())
            .map_err(fail)
    })
}

pub(super) fn enrollments_resource() -> Resource {
    let resource = table!(enrollments, "enrollments", "Enrollments")
        .field(kit::link("class_id", "classes", "name"))
        .field(kit::link("student_id", "students", "name"))
        .field(
            kit::status(&[
                ("pending", "Pending", Tone::Warning),
                ("approved", "Approved", Tone::Info),
                ("enrolled", "Enrolled", Tone::Success),
                ("rejected", "Rejected", Tone::Danger),
                ("withdrawn", "Withdrawn", Tone::Neutral),
            ])
            .component("enrollment-steps"),
        )
        .field(Field::datetime("created_at").readonly().sortable())
        .before_save(|mut form| async move {
            if form.is_new() {
                form.set("status", "pending");
            }
            Ok(form)
        })
        .scope("pending", "Waiting", || {
            Condition::all().add(enrollments::Column::Status.eq("pending"))
        })
        .count_scopes()
        .has_many("tuition_payments", "enrollment_id")
        .has_many("attendance_records", "enrollment_id")
        .exportable();
    let resource = flow(
        resource,
        PATH,
        "enrollments",
        &[
            step("approve", "Approve", &["pending"], "approved").then(approve),
            step("enroll", "Enroll", &["approved"], "enrolled").then(enroll),
            step("reject", "Reject", &["pending", "approved"], "rejected"),
            step("withdraw", "Withdraw", &["enrolled"], "withdrawn").then(withdraw),
        ],
    );
    open(
        resource,
        "Teaching",
        "clipboard-document-check",
        Access::Work,
    )
}

pub(super) fn tuition() -> Resource {
    let resource = table!(tuition_payments, "tuition_payments", "Tuition")
        .field(Field::belongs_to("enrollment_id", "enrollments", "id"))
        .field(kit::vnd("amount"))
        .field(Field::date("due_on").sortable())
        .field(kit::status(&[
            ("unpaid", "Unpaid", Tone::Warning),
            ("paid", "Paid", Tone::Success),
            ("overdue", "Overdue", Tone::Danger),
            ("canceled", "Cancelled", Tone::Neutral),
        ]))
        .field(Field::datetime("paid_at").readonly())
        .scope("late", "Past due", || {
            Condition::all()
                .add(tuition_payments::Column::Status.is_in(["unpaid", "overdue"]))
                .add(tuition_payments::Column::DueOn.lt(Utc::now().date_naive()))
        })
        .count_scopes()
        .exportable();
    let resource = flow(
        resource,
        PATH,
        "tuition_payments",
        &[
            step("paid", "Mark paid", &["unpaid", "overdue"], "paid").then(|txn, id, _| {
                Box::pin(async move {
                    let now = Utc::now().fixed_offset();
                    kit::update(txn, "tuition_payments", id, vec![("paid_at", now.into())])
                        .await
                        .map(|_| ())
                })
            }),
            step("overdue", "Mark overdue", &["unpaid"], "overdue"),
        ],
    );
    open(resource, "Finance", "banknotes", Access::Work)
}
