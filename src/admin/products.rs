use std::time::Duration;

use activeadmin::{CustomAction, Field, GridCard, Nested, Resource, Summary, Tone};
use sea_orm::{sea_query::Expr, ColumnTrait, Condition, EntityTrait, QueryFilter};

use crate::models::_entities::{product_tags, products, reviews};

const STATUSES: &[(&str, &str)] = &[("draft", "Draft"), ("active", "Active"), ("archived", "Archived")];

pub fn resource() -> Resource {
    Resource::new::<products::Entity, products::ActiveModel>("products", "Products")
        .group("Catalog")
        .icon("box")
        .authorize(super::allowed)
        .title("name")
        .field(Field::file("image").accept(&["image/*"]).label("Photo").max_size(2_000_000))
        .field(Field::text("name").required().searchable().sortable())
        .field(Field::text("sku").label("SKU").required().searchable().sortable().copyable())
        .field(Field::belongs_to("category_id", "categories", "name").label("Category").filterable())
        .field(
            Field::select("status", STATUSES)
                .color("draft", Tone::Warning)
                .color("active", Tone::Success)
                .color("archived", Tone::Neutral)
                .required()
                .filterable()
                .inline_editable(),
        )
        .field(Field::money("price_cents").label("Price").currency("USD").required().sortable().filterable())
        .field(Field::number("stock").summary(Summary::Sum).summary(Summary::Avg).sortable().filterable().inline_editable())
        .field(Field::stars("rating").sortable().optional())
        .field(Field::boolean("featured").toggle().filterable())
        .field(Field::color_picker("color").hide_on_index())
        .field(
            Field::many_to_many::<product_tags::Entity, product_tags::ActiveModel>(
                "tags", "tags", "name", ("product_id", "tag_id"),
            )
            .hide_on_index(),
        )
        .field(Field::date("released_on").label("Released").sortable().filterable())
        .field(Field::rich_text("description").hide_on_index())
        .field(Field::datetime("created_at").label("Created").sortable().hide_on_form())
        .has_many("reviews", "product_id")
        .nested(Nested::on_form().limit(20))
        .default_sort_desc("created_at")
        .scope("active", "Active", || Condition::all().add(products::Column::Status.eq("active")))
        .scope("low", "Low stock", || Condition::all().add(products::Column::Stock.lt(10)))
        .scope("featured", "Featured", || Condition::all().add(products::Column::Featured.eq(true)))
        .count_scopes()
        .dynamic_filters()
        .row_tone(|row| (row["stock"].as_i64() == Some(0)).then_some(Tone::Danger))
        .grid(|row| GridCard {
            title: row["name"].as_str().unwrap_or_default().to_owned(),
            body: row["sku"].as_str().map(str::to_owned),
            badge: row["status"].as_str().map(str::to_owned),
            cover: row["image"].as_str().and_then(crate::controllers::covers::url),
        })
        .avatar("image")
        .action(set_status("publish", "Publish", "active"))
        .action(set_status("archive", "Archive", "archived").confirm())
        .bulk_editable(&["status", "category_id", "featured"])
        .exportable()
        .importable(&["name", "sku", "stock", "status"])
        .soft_delete("deleted_at")
        .undoable_delete()
        .lockable(Duration::from_secs(120))
        .versions(20)
        .comments(|ctx, pid| async move { super::allowed(ctx, pid, activeadmin::Action::Update).await })
}

fn set_status(key: &'static str, label: &str, status: &'static str) -> CustomAction {
    CustomAction::new(key, label, move |ctx, ids| async move {
        let ids: Vec<i64> = ids.iter().filter_map(|id| id.to_string().parse().ok()).collect();
        let done = products::Entity::update_many()
            .col_expr(products::Column::Status, Expr::value(status))
            .filter(products::Column::Id.is_in(ids))
            .exec(&ctx.db)
            .await
            .map_err(|e| e.to_string())?;
        Ok(format!("Updated: {}", done.rows_affected))
    })
}

pub fn reviews() -> Resource {
    Resource::new::<reviews::Entity, reviews::ActiveModel>("reviews", "Reviews")
        .group("Sales")
        .icon("star")
        .authorize(super::allowed)
        .title("title")
        .field(Field::text("title").required().searchable())
        .field(Field::belongs_to("product_id", "products", "name").label("Product").required().filterable())
        .field(Field::belongs_to("customer_id", "customers", "name").label("Customer").required().filterable())
        .field(Field::stars("rating").required().sortable())
        .field(Field::textarea("body").searchable())
        .field(Field::boolean("approved").toggle().filterable().inline_editable())
        .field(Field::datetime("created_at").label("Written").sortable().hide_on_form())
        .default_sort_desc("created_at")
        .scope("pending", "Waiting for approval", || Condition::all().add(reviews::Column::Approved.eq(false)))
        .count_scopes()
}
