//! Who is at work, drawn by `assets/admin/hr.js`.

use activeadmin::{ActiveAdmin, Card, DashboardCardContext};
use chrono::{Datelike, Duration};
use sea_orm::{ColumnTrait, DbErr, EntityTrait, QueryFilter, QueryOrder};
use serde_json::{json, Value};

use super::attendance::today;
use crate::admin::{role, Role};
use crate::models::_entities::{attendances, contracts, departments, employees, leave_requests};

fn fail(error: DbErr) -> String {
    error.to_string()
}

async fn overview(card: DashboardCardContext) -> Result<Value, String> {
    let db = &card.app.db;
    let today = today();
    let people = employees::Entity::find()
        .filter(employees::Column::Status.ne("left"))
        .order_by_asc(employees::Column::Name)
        .all(db)
        .await
        .map_err(fail)?;
    let records = attendances::Entity::find()
        .filter(attendances::Column::Day.gte(today - Duration::days(70)))
        .all(db)
        .await
        .map_err(fail)?;
    let leave = leave_requests::Entity::find().all(db).await.map_err(fail)?;
    // Early in the day, or on a day off, show the last day anyone came.
    let shown = records
        .iter()
        .map(|r| r.day)
        .filter(|d| *d <= today)
        .max()
        .unwrap_or(today);
    let active: Vec<&employees::Model> = people.iter().filter(|e| e.status == "active").collect();

    let came = |day| {
        let n = active
            .iter()
            .filter(|e| {
                records
                    .iter()
                    .any(|r| r.employee_id == e.id && r.day == day)
            })
            .count();
        (n * 100).checked_div(active.len()).unwrap_or(0)
    };
    let earlier = records.iter().map(|r| r.day).filter(|d| *d < shown).max();

    let wall: Vec<Value> = people
        .iter()
        .map(|e| {
            let away = leave.iter().any(|l| {
                l.employee_id == e.id
                    && l.status == "approved"
                    && l.starts_on <= shown
                    && l.ends_on >= shown
            });
            let state = if records
                .iter()
                .any(|r| r.employee_id == e.id && r.day == shown)
            {
                "in"
            } else if away {
                "leave"
            } else {
                "out"
            };
            json!({ "id": e.id, "name": e.name, "state": state })
        })
        .collect();
    let here = active
        .iter()
        .filter(|e| {
            records
                .iter()
                .any(|r| r.employee_id == e.id && r.day == shown)
        })
        .count();

    // Eight weeks of Monday to Friday, the share of active people who came.
    let monday = today - Duration::days(i64::from(today.weekday().num_days_from_monday()));
    let weeks: Vec<Value> = (0..8)
        .rev()
        .map(|back| {
            let start = monday - Duration::weeks(back);
            let days: Vec<Value> = (0..5)
                .map(|offset| {
                    let day = start + Duration::days(offset);
                    let came = records.iter().filter(|r| r.day == day).count();
                    let share = (day <= today)
                        .then(|| (came * 100).checked_div(active.len()).unwrap_or(0).min(100));
                    json!({ "day": day, "share": share })
                })
                .collect();
            json!(days)
        })
        .collect();

    let teams: Vec<Value> = departments::Entity::find()
        .order_by_asc(departments::Column::Id)
        .all(db)
        .await
        .map_err(fail)?
        .iter()
        .filter_map(|d| {
            let n = people.iter().filter(|e| e.department_id == d.id).count();
            (n > 0).then(|| json!([d.name, n]))
        })
        .collect();

    // Leave that touches the next two weeks, waiting or approved.
    let until = today + Duration::days(13);
    let mut coming: Vec<&leave_requests::Model> = leave
        .iter()
        .filter(|l| l.status == "pending" || l.status == "approved")
        .filter(|l| l.ends_on >= today && l.starts_on <= until)
        .collect();
    coming.sort_by_key(|l| (l.starts_on, l.id));
    let away: Vec<Value> = coming
        .into_iter()
        .take(8)
        .map(|l| {
            let name = people
                .iter()
                .find(|e| e.id == l.employee_id)
                .map(|e| &e.name);
            json!({
                "id": l.id, "name": name, "status": l.status,
                "from": (l.starts_on - today).num_days(), "to": (l.ends_on - today).num_days(),
            })
        })
        .collect();

    let ending = contracts::Entity::find()
        .filter(contracts::Column::Status.eq("active"))
        .filter(contracts::Column::EndsOn.lte(today + Duration::days(30)))
        .all(db)
        .await
        .map_err(fail)?
        .len();
    // Pay is for admins only.
    let wages = (role(&card.app, &card.user_pid).await == Some(Role::Admin))
        .then(|| people.iter().map(|e| e.salary).sum::<i64>());

    Ok(json!({
        "employees": people.len(),
        "active": active.len(),
        "attendance": (here * 100).checked_div(active.len()).unwrap_or(0),
        "attendance_before": earlier.map(came),
        "asked_days": leave.iter().filter(|l| l.status == "pending").map(|l| l.days).sum::<i64>(),
        "pending": leave.iter().filter(|l| l.status == "pending").count(),
        "approved": leave.iter().filter(|l| l.status == "approved").count(),
        "rejected": leave.iter().filter(|l| l.status == "rejected").count(),
        "ending": ending,
        "wages": wages,
        "wall": wall,
        "weeks": weeks,
        "teams": teams,
        "away": away,
        "shown": shown,
        "today": today,
    }))
}

pub fn cards(panel: ActiveAdmin) -> ActiveAdmin {
    panel.card(
        Card::custom("overview", "Overview", |card| async move {
            overview(card).await
        })
        .component("hr-board")
        .size(4, 1)
        .display_header(false),
    )
}
