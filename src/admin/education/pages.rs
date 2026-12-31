//! The data of the week's timetable and the gradebook.

use activeadmin::Context;
use activeadmin::{ActiveAdmin, Page};
use chrono::{Datelike, Duration, Utc};
use sea_orm::{ColumnTrait, EntityTrait, QueryFilter, QueryOrder};
use serde_json::{json, Value};

use crate::models::_entities::{
    class_schedules, classes, courses, enrollments, grades, students, teachers,
};

fn fail(error: sea_orm::DbErr) -> String {
    error.to_string()
}

async fn timetable(ctx: Context, week: i64) -> Result<Value, String> {
    let today = Utc::now().date_naive();
    let monday = today - Duration::days(i64::from(today.weekday().num_days_from_monday()))
        + Duration::weeks(week);
    let lessons = class_schedules::Entity::find()
        .order_by_asc(class_schedules::Column::StartsAt)
        .all(&ctx.db)
        .await
        .map_err(fail)?;
    let groups = classes::Entity::find().all(&ctx.db).await.map_err(fail)?;
    let courses = courses::Entity::find().all(&ctx.db).await.map_err(fail)?;
    let teachers = teachers::Entity::find().all(&ctx.db).await.map_err(fail)?;
    let days: Vec<Value> = (0..7)
        .map(|offset| {
            let date = monday + Duration::days(offset);
            let lessons: Vec<Value> = lessons
                .iter()
                .filter(|l| l.starts_at.date_naive() == date)
                .filter_map(|l| {
                    let class = groups.iter().find(|c| c.id == l.class_id)?;
                    Some(json!({
                        "class_id": class.id,
                        "class": class.name,
                        "course": courses.iter().find(|c| c.id == class.course_id).map(|c| &c.name),
                        "teacher": teachers.iter().find(|t| t.id == class.teacher_id).map(|t| &t.name),
                        "room": l.room,
                        "from": l.starts_at,
                        "to": l.ends_at,
                    }))
                })
                .collect();
            json!({ "date": date, "lessons": lessons })
        })
        .collect();
    Ok(json!({ "week": week, "days": days }))
}

async fn gradebook(ctx: Context, chosen: Option<i64>) -> Result<Value, String> {
    let groups = classes::Entity::find()
        .order_by_asc(classes::Column::Name)
        .all(&ctx.db)
        .await
        .map_err(fail)?;
    let Some(class) = groups
        .iter()
        .find(|c| Some(c.id) == chosen)
        .or_else(|| groups.first())
    else {
        return Ok(json!({ "classes": [], "rows": [], "seated": 0, "capacity": 0, "average": 0 }));
    };
    let seats = enrollments::Entity::find()
        .filter(enrollments::Column::ClassId.eq(class.id))
        .filter(enrollments::Column::Status.eq("enrolled"))
        .find_also_related(students::Entity)
        .all(&ctx.db)
        .await
        .map_err(fail)?;
    let marks = grades::Entity::find()
        .filter(grades::Column::EnrollmentId.is_in(seats.iter().map(|(e, _)| e.id)))
        .all(&ctx.db)
        .await
        .map_err(fail)?;
    let rows: Vec<Value> = seats
        .iter()
        .filter_map(|(seat, student)| {
            let mark = marks.iter().find(|g| g.enrollment_id == seat.id)?;
            Some(json!({
                "id": mark.id,
                "student": student.as_ref().map(|s| &s.name),
                "assignment": mark.assignment,
                "midterm": mark.midterm,
                "final": mark.final_score,
                "total": mark.total,
                "status": mark.status,
            }))
        })
        .collect();
    let average = marks
        .iter()
        .map(|m| m.total)
        .sum::<i64>()
        .checked_div(marks.len() as i64)
        .unwrap_or(0);
    Ok(json!({
        "classes": groups.iter().map(|c| json!({ "id": c.id, "name": c.name })).collect::<Vec<_>>(),
        "class": class.id,
        "capacity": class.capacity,
        "seated": seats.len(),
        "average": average,
        "rows": rows,
    }))
}

pub fn pages(panel: ActiveAdmin) -> ActiveAdmin {
    panel
        .page(
            Page::new("timetable", "This week")
                .group("Teaching")
                .icon("heroicon:calendar-days")
                .load(|request| {
                    let week = request.params.get("week").and_then(|w| w.parse().ok());
                    timetable(request.ctx, week.unwrap_or(0_i64).clamp(-52, 52))
                }),
        )
        .page(
            Page::new("gradebook", "Gradebook")
                .group("Results")
                .icon("heroicon:book-open")
                .load(|request| {
                    let class = request.params.get("class").and_then(|c| c.parse().ok());
                    gradebook(request.ctx, class)
                }),
        )
}
