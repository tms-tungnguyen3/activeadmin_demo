use crate::admin::kit::{self, count_card, share_card};
use crate::models::_entities::posts;
use activeadmin::{ActiveAdmin, Card};
use sea_orm::{EntityTrait, QueryOrder, QuerySelect};

pub(super) fn cards(panel: ActiveAdmin) -> ActiveAdmin {
    panel
        .card(count_card("posts", "Posts", "posts", None))
        .card(count_card(
            "published",
            "Published",
            "posts",
            Some(("status", "published")),
        ))
        .card(count_card(
            "drafts",
            "Drafts",
            "posts",
            Some(("status", "draft")),
        ))
        .card(count_card(
            "review",
            "Waiting for review",
            "posts",
            Some(("status", "pending_review")),
        ))
        .card(count_card(
            "scheduled",
            "Scheduled",
            "posts",
            Some(("status", "scheduled")),
        ))
        .card(kit::sum_card("views", "Views", "posts", "views", None).suffix(""))
        .card(share_card(
            "by_status",
            "Posts by status",
            "posts",
            "status",
        ))
        .card(Card::bars("top", "Most viewed", |ctx| async move {
            Ok(posts::Entity::find()
                .order_by_desc(posts::Column::Views)
                .limit(7)
                .all(&ctx.db)
                .await
                .map_err(|e| e.to_string())?
                .into_iter()
                .map(|p| (p.title, p.views as f64))
                .collect())
        }))
}
