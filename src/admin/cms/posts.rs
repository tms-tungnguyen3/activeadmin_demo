use super::slug::*;
use super::PATH;
use crate::admin::kit::{self, flow, open, step, Access, Done, Step};
use crate::models::_entities::{post_tags, posts};
use activeadmin::{Field, Resource, Slot, Tone};
use chrono::{DateTime, Utc};
use sea_orm::{ColumnTrait, Condition, DatabaseTransaction};

pub(super) const STATUS: &[kit::Choice] = &[
    ("draft", "Draft", Tone::Neutral),
    ("pending_review", "Pending review", Tone::Warning),
    ("scheduled", "Scheduled", Tone::Info),
    ("published", "Published", Tone::Success),
    ("archived", "Archived", Tone::Danger),
];

pub(super) fn publish(txn: &DatabaseTransaction, id: i64, _was: String) -> Done<'_> {
    Box::pin(async move {
        let now = Utc::now().fixed_offset();
        kit::update(txn, "posts", id, vec![("published_at", now.into())])
            .await
            .map(|_| ())
    })
}

/// Only a post with a time still ahead can be scheduled.
pub(super) fn schedule(txn: &DatabaseTransaction, id: i64, _was: String) -> Done<'_> {
    Box::pin(async move {
        match kit::get::<Option<DateTime<chrono::FixedOffset>>, _>(txn, "posts", id, "publish_at")
            .await?
        {
            Some(at) if at > Utc::now() => Ok(()),
            _ => Err("set \"Publish at\" to a time ahead first".into()),
        }
    })
}

pub(super) fn unpublish(txn: &DatabaseTransaction, id: i64, _was: String) -> Done<'_> {
    Box::pin(async move {
        let nothing = sea_orm::sea_query::Expr::value(Option::<DateTime<Utc>>::None);
        kit::update(txn, "posts", id, vec![("published_at", nothing)])
            .await
            .map(|_| ())
    })
}

pub(super) const STEPS: &[Step] = &[
    step("submit", "Submit for review", &["draft"], "pending_review"),
    step(
        "approve",
        "Approve and publish",
        &["pending_review", "scheduled"],
        "published",
    )
    .then(publish),
    step("reject", "Send back", &["pending_review"], "draft"),
    step(
        "schedule",
        "Schedule",
        &["draft", "pending_review"],
        "scheduled",
    )
    .then(schedule),
    step(
        "unpublish",
        "Unpublish",
        &["published", "scheduled"],
        "draft",
    )
    .then(unpublish),
    step("archive", "Archive", &["draft", "published"], "archived").then(unpublish),
    step("restore", "Restore", &["archived"], "draft"),
];

pub(super) fn post_resource() -> Resource {
    let resource = table!(posts, "posts", "Posts")
        .title("title")
        .field(kit::name("title").required())
        .field(
            Field::text("slug")
                .optional()
                .unique()
                .help("Filled from the title when left empty")
                .hidden_by_default(),
        )
        .field(kit::link("author_id", "authors", "name"))
        .field(kit::link("category_id", "post_categories", "name"))
        .field(Field::many_to_many::<
            post_tags::Entity,
            post_tags::ActiveModel,
        >("tags", "tags", "name", ("post_id", "tag_id")))
        .field(Field::rich_text("body"))
        .field(Field::file("cover").accept(&["image/*"]).hide_on_index())
        .sidebar([
            kit::status(STATUS).component("post-state"),
            Field::datetime("publish_at").optional(),
            Field::datetime("published_at").readonly().sortable(),
            Field::number("views").readonly().sortable(),
        ])
        .panel(
            "SEO",
            [
                Field::text("seo_title").hide_on_index(),
                Field::textarea("seo_description").hide_on_index(),
            ],
        )
        .scope("review", "Waiting for review", || {
            Condition::all().add(posts::Column::Status.eq("pending_review"))
        })
        .scope("published", "Published", || {
            Condition::all().add(posts::Column::Status.eq("published"))
        })
        .scope("draft", "Drafts", || {
            Condition::all().add(posts::Column::Status.eq("draft"))
        })
        .count_scopes()
        .calendar("publish_at", None)
        .versions(30)
        .slot(Slot::ShowAfterFields, "post-preview")
        .duplicable()
        .duplicate_except(&["slug", "status", "published_at", "views"])
        .has_many("post_comments", "post_id")
        .exportable();
    open(
        flow(titled(resource), PATH, "posts", STEPS),
        "Content",
        "newspaper",
        Access::Work,
    )
}

pub(super) fn comments() -> Resource {
    let resource = table!(post_comments, "post_comments", "Comments")
        .field(kit::link("post_id", "posts", "title"))
        .field(kit::name("name").required())
        .field(Field::textarea("body").required())
        .field(kit::status(&[
            ("pending", "Pending", Tone::Warning),
            ("approved", "Approved", Tone::Success),
            ("spam", "Spam", Tone::Danger),
        ]));
    let resource = flow(
        resource,
        PATH,
        "post_comments",
        &[
            step("approve", "Approve", &["pending", "spam"], "approved"),
            step("spam", "Mark as spam", &["pending", "approved"], "spam"),
        ],
    );
    open(resource, "Content", "chat-bubble-left", Access::Work)
}
