use activeadmin::{Field, Resource};

use crate::models::_entities::{assets as asset, categories as category, tags as tag};

pub fn categories() -> Resource {
    Resource::new::<category::Entity, category::ActiveModel>("categories", "Categories")
        .group("Catalog")
        .icon("folder")
        .authorize(super::allowed)
        .title("name")
        .field(Field::text("name").required().searchable().sortable())
        .field(Field::belongs_to("parent_id", "categories", "name").label("Parent"))
        .field(Field::number("position").sortable())
        .has_many("products", "category_id")
        .tree("parent_id")
}

pub fn tags() -> Resource {
    Resource::new::<tag::Entity, tag::ActiveModel>("tags", "Tags")
        .group("Catalog")
        .icon("tag")
        .authorize(super::allowed)
        .title("name")
        .field(Field::text("name").required().searchable().sortable())
}

pub fn assets() -> Resource {
    Resource::new::<asset::Entity, asset::ActiveModel>("assets", "")
        .group("Catalog")
        .authorize(super::allowed)
        .title("name")
        .field(Field::text("name").required().searchable().sortable())
        .field(Field::file("file").required().max_size(2_000_000))
}
