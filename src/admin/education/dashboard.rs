use super::curriculum::*;
use crate::admin::kit::{self, count_card, share_card};
use crate::models::_entities::{classes, courses, enrollments};
use activeadmin::{ActiveAdmin, Card};
use sea_orm::{ColumnTrait, EntityTrait, QueryFilter};

pub(super) fn cards(panel: ActiveAdmin) -> ActiveAdmin {
    panel
        .card(count_card("students", "Students", "students", None))
        .card(count_card("teachers", "Teachers", "teachers", None))
        .card(count_card("courses", "Open courses", "courses", None))
        .card(count_card("classes", "Classes", "classes", None))
        .card(count_card(
            "pending",
            "Waiting enrollments",
            "enrollments",
            Some(("status", "pending")),
        ))
        .card(
            Card::value("attendance", "Attendance", |ctx| async move {
                let present = kit::count(
                    &ctx.db,
                    "attendance_records",
                    &[("status", "present".into())],
                )
                .await?;
                let all = kit::count(&ctx.db, "attendance_records", &[]).await?;
                Ok((present * 100).checked_div(all).unwrap_or(0))
            })
            .suffix("%"),
        )
        .card(kit::sum_card(
            "collected",
            "Tuition collected",
            "tuition_payments",
            "amount",
            Some(("status", "paid")),
        ))
        .card(share_card(
            "enrollment",
            "Enrollments by status",
            "enrollments",
            "status",
        ))
        .card(Card::bars(
            "by_course",
            "Students by course",
            |ctx| async move {
                let all = courses::Entity::find().all(&ctx.db).await.map_err(fail)?;
                let classes = classes::Entity::find().all(&ctx.db).await.map_err(fail)?;
                let seated = enrollments::Entity::find()
                    .filter(enrollments::Column::Status.eq("enrolled"))
                    .all(&ctx.db)
                    .await
                    .map_err(fail)?;
                Ok(all
                    .into_iter()
                    .map(|course| {
                        let n = seated
                            .iter()
                            .filter(|e| {
                                classes
                                    .iter()
                                    .any(|c| c.id == e.class_id && c.course_id == course.id)
                            })
                            .count();
                        (course.name, n as f64)
                    })
                    .collect())
            },
        ))
}
