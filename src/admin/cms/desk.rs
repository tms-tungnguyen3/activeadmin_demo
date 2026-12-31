//! The data of the editorial desk.

use activeadmin::Context;
use activeadmin::{ActiveAdmin, Page};
use chrono::{Duration, Utc};
use sea_orm::{ColumnTrait, EntityTrait, PaginatorTrait, QueryFilter, QueryOrder, QuerySelect};
use serde_json::{json, Value};

use crate::models::_entities::{authors, post_categories, posts};

fn fail(error: sea_orm::DbErr) -> String {
    error.to_string()
}

/// Status, column title, the next step's button and its action.
const STAGES: [(&str, &str, &str, &str); 3] = [
    ("draft", "Being written", "Submit", "submit"),
    ("pending_review", "To review", "Publish", "approve"),
    ("scheduled", "Scheduled", "Publish now", "approve"),
];

async fn desk(ctx: Context) -> Result<Value, String> {
    let writers = authors::Entity::find().all(&ctx.db).await.map_err(fail)?;
    let categories = post_categories::Entity::find()
        .all(&ctx.db)
        .await
        .map_err(fail)?;
    let mut stages = Vec::new();
    for (status, label, next, action) in STAGES {
        let found = posts::Entity::find().filter(posts::Column::Status.eq(status));
        let total = found.clone().count(&ctx.db).await.map_err(fail)?;
        let cards: Vec<Value> = found
            .order_by_desc(posts::Column::UpdatedAt)
            .limit(8)
            .all(&ctx.db)
            .await
            .map_err(fail)?
            .into_iter()
            .map(|post| {
                json!({
                    "id": post.id,
                    "title": post.title,
                    "author": writers.iter().find(|a| a.id == post.author_id).map(|a| &a.name),
                    "category": categories.iter().find(|c| c.id == post.category_id).map(|c| &c.name),
                    "at": post.publish_at.unwrap_or(post.updated_at),
                })
            })
            .collect();
        stages.push(json!({
            "label": label, "next": next, "action": action, "total": total, "posts": cards,
        }));
    }
    let scheduled = posts::Entity::find()
        .filter(posts::Column::Status.eq("scheduled"))
        .all(&ctx.db)
        .await
        .map_err(fail)?;
    let days: Vec<Value> = (0..14)
        .map(|ahead| {
            let date = Utc::now().date_naive() + Duration::days(ahead);
            let posts: Vec<Value> = scheduled
                .iter()
                .filter(|p| p.publish_at.is_some_and(|at| at.date_naive() == date))
                .map(|p| json!({ "id": p.id, "title": p.title }))
                .collect();
            json!({ "date": date, "posts": posts })
        })
        .collect();
    Ok(json!({ "stages": stages, "days": days }))
}

pub fn pages(panel: ActiveAdmin) -> ActiveAdmin {
    panel.page(
        Page::new("editorial-desk", "Editorial desk")
            .group("Content")
            .icon("heroicon:view-columns")
            .load(|request| desk(request.ctx)),
    )
}
