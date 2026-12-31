use activeadmin::{Field, Resource};

use crate::models::_entities::categories::{ActiveModel, Entity};

pub fn resource() -> Resource {
    Resource::new::<Entity, ActiveModel>("categories", "Categories")
        .field(Field::text("name").searchable().sortable())
        .field(Field::belongs_to("parent_id", "categories", "name"))
        .field(Field::datetime("created_at").readonly().sortable())
        .has_many("products", "category_id")
        .tree("parent_id")
        .icon("heroicon:folder")
        .with(super::catalog)
}
