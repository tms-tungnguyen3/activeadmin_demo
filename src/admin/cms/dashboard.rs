//! The front page of the newsroom, drawn by `assets/admin/cms.js`.

use activeadmin::{ActiveAdmin, Card, DashboardCardContext};
use chrono::{Datelike, Duration, Months, NaiveDate, Utc};
use sea_orm::{DbErr, EntityTrait, QueryOrder};
use serde_json::{json, Value};

use crate::models::_entities::{authors, post_categories, posts};

fn fail(error: DbErr) -> String {
    error.to_string()
}

/// The words of a rich-text body, without its tags.
fn plain(html: &str) -> String {
    let mut tag = false;
    html.chars()
        .filter_map(|c| match c {
            '<' => {
                tag = true;
                Some(' ')
            }
            '>' => {
                tag = false;
                None
            }
            c => (!tag).then_some(c),
        })
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

async fn overview(card: DashboardCardContext) -> Result<Value, String> {
    let db = &card.app.db;
    let today = Utc::now().date_naive();
    let writers = authors::Entity::find().all(db).await.map_err(fail)?;
    let categories = post_categories::Entity::find()
        .all(db)
        .await
        .map_err(fail)?;
    let all = posts::Entity::find()
        .order_by_desc(posts::Column::Views)
        .order_by_asc(posts::Column::Id)
        .all(db)
        .await
        .map_err(fail)?;
    let top: Vec<Value> = all
        .iter()
        .take(6)
        .map(|p| {
            let body = plain(p.body.as_deref().unwrap_or_default());
            json!({
                "id": p.id,
                "title": p.title,
                "views": p.views,
                "author": writers.iter().find(|a| a.id == p.author_id).map(|a| &a.name),
                "category": categories.iter().find(|c| c.id == p.category_id).map(|c| &c.name),
                "teaser": p.seo_description.clone().unwrap_or_else(|| body.chars().take(160).collect()),
            })
        })
        .collect();

    let first = NaiveDate::from_ymd_opt(today.year(), today.month(), 1).ok_or("no such day")?;
    let months: Vec<Value> = (0..6)
        .rev()
        .filter_map(|ago| {
            let month = first.checked_sub_months(Months::new(ago))?;
            let n = all
                .iter()
                .filter_map(|p| p.published_at)
                .filter(|at| {
                    let day = at.date_naive();
                    day.year() == month.year() && day.month() == month.month()
                })
                .count();
            Some(json!([month.format("%m/%Y").to_string(), n]))
        })
        .collect();

    let published_between = |from: i64, to: i64| {
        all.iter()
            .filter_map(|p| p.published_at)
            .filter(|at| {
                let age = (today - at.date_naive()).num_days();
                age >= from && age < to
            })
            .count()
    };

    let by_category: Vec<Value> = categories
        .iter()
        .map(|c| {
            let views: i64 = all
                .iter()
                .filter(|p| p.category_id == c.id)
                .map(|p| p.views)
                .sum();
            json!([c.name, views])
        })
        .collect();

    // Two weeks from the Monday of this one.
    let monday = today - Duration::days(i64::from(today.weekday().num_days_from_monday()));
    let calendar: Vec<Value> = (0..14)
        .map(|offset| {
            let date = monday + Duration::days(offset);
            let on: Vec<Value> = all
                .iter()
                .filter(|p| {
                    let at = match p.status.as_str() {
                        "scheduled" => p.publish_at,
                        "published" => p.published_at,
                        _ => None,
                    };
                    at.is_some_and(|at| at.date_naive() == date)
                })
                .map(|p| json!({ "id": p.id, "title": p.title, "status": p.status }))
                .collect();
            json!({ "date": date, "posts": on, "today": date == today })
        })
        .collect();

    let status = |name: &str| all.iter().filter(|p| p.status == name).count();
    Ok(json!({
        "today": today,
        "posts": all.len(),
        "recent": published_between(0, 30),
        "recent_before": published_between(30, 60),
        "published": status("published"),
        "drafts": status("draft"),
        "review": status("pending_review"),
        "scheduled": status("scheduled"),
        "archived": status("archived"),
        "views": all.iter().map(|p| p.views).sum::<i64>(),
        "top": top,
        "months": months,
        "categories": by_category,
        "calendar": calendar,
    }))
}

pub fn cards(panel: ActiveAdmin) -> ActiveAdmin {
    panel.card(
        Card::custom("overview", "Overview", |card| async move {
            overview(card).await
        })
        .component("cms-board")
        .size(4, 1)
        .display_header(false),
    )
}
