//! The data of the org chart and the attendance map.

use activeadmin::Context;
use activeadmin::{ActiveAdmin, Page};
use chrono::{Datelike, Duration, Utc};
use sea_orm::{ColumnTrait, EntityTrait, QueryFilter, QueryOrder, QuerySelect};
use serde_json::{json, Value};

use crate::models::_entities::{attendances, departments, employees, positions};

fn fail(error: sea_orm::DbErr) -> String {
    error.to_string()
}

async fn org(ctx: Context) -> Result<Value, String> {
    let people = employees::Entity::find()
        .filter(employees::Column::Status.ne("left"))
        .find_also_related(positions::Entity)
        .order_by_asc(employees::Column::Name)
        .all(&ctx.db)
        .await
        .map_err(fail)?;
    let all = departments::Entity::find()
        .order_by_asc(departments::Column::Id)
        .all(&ctx.db)
        .await
        .map_err(fail)?;
    // Names and positions only: never pay.
    let all: Vec<Value> = all
        .iter()
        .map(|d| {
            let members: Vec<Value> = people
                .iter()
                .filter(|(e, _)| e.department_id == d.id)
                .map(|(e, p)| {
                    json!({ "id": e.id, "name": e.name, "position": p.as_ref().map(|p| &p.title) })
                })
                .collect();
            json!({ "id": d.id, "name": d.name, "parent": d.parent_id, "people": members })
        })
        .collect();
    Ok(json!({ "departments": all }))
}

async fn attendance(ctx: Context) -> Result<Value, String> {
    // The last ten working days, oldest first.
    let today = Utc::now().date_naive();
    let mut days: Vec<_> = (1..30)
        .map(|back| today - Duration::days(back))
        .filter(|d| d.weekday().number_from_monday() <= 5)
        .take(10)
        .collect();
    days.reverse();
    let people = employees::Entity::find()
        .filter(employees::Column::Status.eq("active"))
        .order_by_asc(employees::Column::Name)
        .limit(60)
        .all(&ctx.db)
        .await
        .map_err(fail)?;
    let records = attendances::Entity::find()
        .filter(attendances::Column::Day.gte(days[0]))
        .all(&ctx.db)
        .await
        .map_err(fail)?;
    let rows: Vec<Value> = people
        .iter()
        .map(|person| {
            let minutes: Vec<i64> = days
                .iter()
                .map(|day| {
                    records
                        .iter()
                        .find(|r| r.employee_id == person.id && r.day == *day)
                        .map_or(0, |r| r.minutes)
                })
                .collect();
            json!({ "id": person.id, "name": person.name, "minutes": minutes })
        })
        .collect();
    Ok(json!({ "days": days, "people": rows }))
}

pub fn pages(panel: ActiveAdmin) -> ActiveAdmin {
    panel
        .page(
            Page::new("org-chart", "Org chart")
                .group("Organization")
                .icon("heroicon:share")
                .load(|request| org(request.ctx)),
        )
        .page(
            Page::new("attendance-map", "Attendance map")
                .group("Time")
                .icon("heroicon:table-cells")
                .load(|request| attendance(request.ctx)),
        )
}
