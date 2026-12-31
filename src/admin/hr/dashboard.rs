use super::attendance::*;
use crate::admin::kit::{self, count_card, is_admin, share_card};
use crate::models::_entities::{contracts, employees};
use activeadmin::{ActiveAdmin, Card};
use chrono::Duration;
use sea_orm::{ColumnTrait, EntityTrait, QueryFilter};

pub(super) fn cards(panel: ActiveAdmin) -> ActiveAdmin {
    panel
        .card(count_card("employees", "Employees", "employees", None))
        .card(count_card(
            "active",
            "Active",
            "employees",
            Some(("status", "active")),
        ))
        .card(count_card(
            "pending",
            "Leave waiting",
            "leave_requests",
            Some(("status", "pending")),
        ))
        .card(
            Card::value("attendance", "Attendance today", |ctx| async move {
                let here = kit::count(&ctx.db, "attendances", &[("day", today().into())]).await?;
                let all = kit::count(&ctx.db, "employees", &[("status", "active".into())]).await?;
                Ok((here * 100).checked_div(all).unwrap_or(0))
            })
            .suffix("%"),
        )
        .card(Card::value(
            "ending",
            "Contracts ending soon",
            |ctx| async move {
                let rows = contracts::Entity::find()
                    .filter(contracts::Column::Status.eq("active"))
                    .filter(contracts::Column::EndsOn.lte(today() + Duration::days(30)))
                    .all(&ctx.db)
                    .await
                    .map_err(|e| e.to_string())?;
                Ok(rows.len() as i64)
            },
        ))
        .card(
            Card::value("wages", "Monthly salaries", |ctx| async move {
                let rows = employees::Entity::find()
                    .filter(employees::Column::Status.ne("left"))
                    .all(&ctx.db)
                    .await
                    .map_err(|e| e.to_string())?;
                Ok(rows.iter().map(|e| e.salary).sum::<i64>())
            })
            .format(activeadmin::MetricFormat::Compact)
            .suffix(" ₫")
            .authorize(is_admin),
        )
        .card(share_card(
            "leave",
            "Leave requests",
            "leave_requests",
            "status",
        ))
        .card(Card::bars(
            "by_department",
            "Employees by department",
            |ctx| async move {
                let fail = |e: sea_orm::DbErr| e.to_string();
                let departments = crate::models::_entities::departments::Entity::find()
                    .all(&ctx.db)
                    .await
                    .map_err(fail)?;
                let people = employees::Entity::find().all(&ctx.db).await.map_err(fail)?;
                Ok(departments
                    .into_iter()
                    .map(|d| {
                        let n = people.iter().filter(|e| e.department_id == d.id).count();
                        (d.name, n as f64)
                    })
                    .collect())
            },
        ))
}
