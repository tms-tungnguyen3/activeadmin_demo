use super::curriculum::*;
use crate::admin::kit::{self, open, Access};
use crate::models::_entities::{class_schedules, classes, enrollments};
use activeadmin::{CustomAction, Field, Id, Resource, Tone};
use chrono::{DateTime, FixedOffset, Utc};
use sea_orm::{ColumnTrait, EntityTrait, QueryFilter, TransactionTrait};

/// Marks everyone enrolled as present today; absences are then edited.
pub(super) fn attendance_button() -> CustomAction {
    CustomAction::new("roll", "Record attendance", |ctx, ids| async move {
        let txn = ctx.db.begin().await.map_err(fail)?;
        let today = Utc::now().date_naive();
        let mut marked = 0;
        for class in ids.iter().copied().filter_map(Id::as_i64) {
            let students = enrollments::Entity::find()
                .filter(enrollments::Column::ClassId.eq(class))
                .filter(enrollments::Column::Status.eq("enrolled"))
                .all(&txn)
                .await
                .map_err(fail)?;
            for student in students {
                let has = kit::count(
                    &txn,
                    "attendance_records",
                    &[("enrollment_id", student.id.into()), ("day", today.into())],
                )
                .await?;
                if has == 0 {
                    kit::insert(
                        &txn,
                        "attendance_records",
                        vec![("enrollment_id", student.id.into()), ("day", today.into())],
                    )
                    .await?;
                    marked += 1;
                }
            }
        }
        txn.commit().await.map_err(fail)?;
        Ok(format!("{marked} students marked present"))
    })
    .confirm()
}

pub(super) fn classes_resource() -> Resource {
    let resource = table!(classes, "classes", "Classes")
        .title("name")
        .field(kit::name("name").unique().required())
        .field(kit::link("course_id", "courses", "name"))
        .field(kit::link("semester_id", "semesters", "name"))
        .field(kit::link("teacher_id", "teachers", "name"))
        .field(Field::number("capacity").min(1).default(30).sortable())
        .has_many("class_schedules", "class_id")
        .has_many("enrollments", "class_id")
        .has_many("exams", "class_id")
        .action(attendance_button());
    open(resource, "Teaching", "user-group", Access::Setup)
}

pub(super) fn schedules() -> Resource {
    let resource = table!(class_schedules, "class_schedules", "Timetable")
        .field(kit::link("class_id", "classes", "name"))
        .field(Field::datetime("starts_at").required().sortable())
        .field(Field::datetime("ends_at").required())
        .field(Field::text("room").required().filterable())
        .before_save(|form| async move {
            let value = |key: &str| {
                form.values
                    .get(key)
                    .or_else(|| form.before.as_ref().and_then(|b| b.get(key)))
                    .cloned()
                    .unwrap_or_default()
            };
            let time = |key: &str| {
                value(key)
                    .as_str()
                    .and_then(|v| DateTime::<FixedOffset>::parse_from_rfc3339(v).ok())
            };
            let (Some(from), Some(to)) = (time("starts_at"), time("ends_at")) else {
                return Err("Choose both times".into());
            };
            if to <= from {
                return Err("The lesson ends before it starts".into());
            }
            let id = form.before.as_ref().and_then(|b| b["id"].as_i64());
            let class = value("class_id");
            let class = class.as_i64().or_else(|| class.as_str()?.parse().ok());
            let room = value("room");
            let all_classes = classes::Entity::find()
                .all(&form.ctx.db)
                .await
                .map_err(fail)?;
            let teacher = |class: Option<i64>| {
                all_classes
                    .iter()
                    .find(|c| Some(c.id) == class)
                    .map(|c| c.teacher_id)
            };
            for other in class_schedules::Entity::find()
                .all(&form.ctx.db)
                .await
                .map_err(fail)?
            {
                if Some(other.id) == id || !(from < other.ends_at && other.starts_at < to) {
                    continue;
                }
                if room.as_str() == Some(other.room.as_str()) {
                    return Err(format!("Room {} is taken then", other.room));
                }
                if teacher(class) == teacher(Some(other.class_id)) {
                    return Err("The teacher has another class then".into());
                }
            }
            Ok(form)
        })
        .calendar("starts_at", Some("ends_at"));
    open(resource, "Teaching", "calendar-days", Access::Setup)
}

pub(super) fn attendance_resource() -> Resource {
    let resource = table!(attendance_records, "attendance_records", "Attendance")
        .field(Field::belongs_to("enrollment_id", "enrollments", "id"))
        .field(Field::date("day").sortable().filterable())
        .field(kit::pick(
            "status",
            &[
                ("present", "Present", Tone::Success),
                ("late", "Late", Tone::Warning),
                ("absent", "Absent", Tone::Danger),
            ],
        ))
        .exportable();
    open(resource, "Teaching", "check-circle", Access::Work)
}
