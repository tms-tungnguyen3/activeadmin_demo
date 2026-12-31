//! The campus board, drawn by `assets/admin/education.js`.

use activeadmin::{ActiveAdmin, Card, DashboardCardContext};
use chrono::Utc;
use sea_orm::{DbErr, EntityTrait, QueryOrder};
use serde_json::{json, Value};

use crate::models::_entities::{
    attendance_records, class_schedules, classes, courses, enrollments, grades, students, teachers,
    tuition_payments,
};

fn fail(error: DbErr) -> String {
    error.to_string()
}

async fn overview(card: DashboardCardContext) -> Result<Value, String> {
    let db = &card.app.db;
    let now = Utc::now();
    let groups = classes::Entity::find()
        .order_by_asc(classes::Column::Name)
        .all(db)
        .await
        .map_err(fail)?;
    let courses = courses::Entity::find().all(db).await.map_err(fail)?;
    let teachers = teachers::Entity::find().all(db).await.map_err(fail)?;
    let seats = enrollments::Entity::find().all(db).await.map_err(fail)?;
    let seated = |class: i64| {
        seats
            .iter()
            .filter(|e| e.class_id == class && e.status == "enrolled")
            .count()
    };

    // The next lessons from today on.
    let lessons: Vec<Value> = class_schedules::Entity::find()
        .order_by_asc(class_schedules::Column::StartsAt)
        .all(db)
        .await
        .map_err(fail)?
        .iter()
        .filter(|l| l.starts_at.date_naive() >= now.date_naive())
        .filter_map(|l| {
            let class = groups.iter().find(|c| c.id == l.class_id)?;
            Some(json!({
                "class": class.name,
                "id": class.id,
                "teacher": teachers.iter().find(|t| t.id == class.teacher_id as i64).map(|t| &t.name),
                "room": l.room,
                "from": l.starts_at,
                "to": l.ends_at,
            }))
        })
        .take(6)
        .collect();

    let rooms: Vec<Value> = groups
        .iter()
        .map(|c| {
            json!({
                "id": c.id, "name": c.name, "capacity": c.capacity,
                "seated": seated(c.id),
            })
        })
        .collect();

    let by_course: Vec<Value> = courses
        .iter()
        .map(|course| {
            let n: usize = groups
                .iter()
                .filter(|c| c.course_id == course.id)
                .map(|c| seated(c.id))
                .sum();
            json!([course.name, n])
        })
        .collect();

    let fees = tuition_payments::Entity::find()
        .all(db)
        .await
        .map_err(fail)?;
    let money = |status: &str| {
        fees.iter()
            .filter(|f| f.status == status)
            .map(|f| f.amount)
            .sum::<i64>()
    };

    let marks = grades::Entity::find().all(db).await.map_err(fail)?;
    let mut spread = [0i64; 10];
    for mark in &marks {
        spread[(mark.total / 10).clamp(0, 9) as usize] += 1;
    }

    let records = attendance_records::Entity::find()
        .all(db)
        .await
        .map_err(fail)?;
    let present = records.iter().filter(|r| r.status == "present").count();
    let status = |name: &str| seats.iter().filter(|e| e.status == name).count();

    let students = students::Entity::find().all(db).await.map_err(fail)?;
    // Created in the thirty days ending `back` days ago.
    let within = |age: chrono::Duration, back: i64| {
        age >= chrono::Duration::days(back) && age < chrono::Duration::days(back + 30)
    };
    let joined = |back| {
        students
            .iter()
            .filter(|s| within(now.fixed_offset() - s.created_at, back))
            .count()
    };
    let signed = |back| {
        seats
            .iter()
            .filter(|s| within(now.fixed_offset() - s.created_at, back))
            .count()
    };
    let places: i64 = groups.iter().map(|c| c.capacity).sum();
    let filled = status("enrolled") as i64;

    Ok(json!({
        "students": students.len(),
        "joined": joined(0),
        "joined_before": joined(30),
        "signed": signed(0),
        "signed_before": signed(30),
        "places": places,
        "filled": filled,
        "teachers": teachers.len(),
        "courses": courses.len(),
        "classes": groups.len(),
        "attendance": (present * 100).checked_div(records.len()).unwrap_or(0),
        "lessons": lessons,
        "rooms": rooms,
        "by_course": by_course,
        "enrollments": {
            "pending": status("pending"), "approved": status("approved"),
            "enrolled": status("enrolled"), "rejected": status("rejected"),
            "withdrawn": status("withdrawn"),
        },
        "tuition": { "paid": money("paid"), "unpaid": money("unpaid"), "overdue": money("overdue") },
        "spread": spread,
    }))
}

pub fn cards(panel: ActiveAdmin) -> ActiveAdmin {
    panel.card(
        Card::custom("overview", "Overview", |card| async move {
            overview(card).await
        })
        .component("edu-board")
        .size(4, 1)
        .display_header(false),
    )
}
