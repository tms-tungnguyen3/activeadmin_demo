use activeadmin::{Field, GridCard, Nested, Resource};
use sea_orm::{ColumnTrait, Condition};

use crate::models::_entities::products::{ActiveModel, Column, Entity};

pub fn resource() -> Resource {
    Resource::new::<Entity, ActiveModel>("products", "Products")
        .title("name")
        .field(Field::text("name").searchable().sortable())
        .field(
            Field::file("image")
                .accept(&["image/*"])
                .max_size(2 * 1024 * 1024),
        )
        .field(Field::textarea("description"))
        .field(Field::belongs_to("category_id", "categories", "name").filterable())
        .panel(
            "Pricing",
            [
                Field::number("price").filterable().sortable(),
                // What it costs us: only admins see it.
                Field::money("cost")
                    .currency("VND")
                    .visible_if(crate::admin::kit::is_admin),
            ],
        )
        .panel(
            "Pictures",
            [Field::files("photos").accept(&["image/*"]).hide_on_index()],
        )
        .view_type("catalog")
        .default_view_type("catalog")
        .soft_delete("deleted_at")
        .versions(20)
        .exportable()
        .has_many("reviews", "product_id")
        .panel(
            "Publishing",
            [
                Field::boolean("active").filterable(),
                Field::date("published_on").sortable(),
                Field::datetime("created_at").readonly().sortable(),
            ],
        )
        .has_many("product_variants", "product_id")
        .nested(Nested::on_form().limit(50))
        .avatar("image")
        .record_images_on_index()
        .grid(|row| GridCard {
            title: row["name"].as_str().unwrap_or_default().to_owned(),
            body: row["description"].as_str().map(str::to_owned),
            cover: None,
            badge: Some(
                if row["active"] == true {
                    "Active"
                } else {
                    "Hidden"
                }
                .to_owned(),
            ),
        })
        .scope("active", "Active", || {
            Condition::all().add(Column::Active.eq(true))
        })
        .scope("hidden", "Hidden", || {
            Condition::all().add(Column::Active.eq(false))
        })
        .count_scopes()
        .icon("heroicon:cube")
        .with(super::catalog)
}
