use activeadmin::{Field, Resource};

use crate::models::_entities::categories::{ActiveModel, Entity};

pub fn resource() -> Resource {
    Resource::new::<Entity, ActiveModel>("categories", "Categories")
        // Everyone let into the panel may do everything here: narrow it as needed.
        .authorize(|_, _, _| async { true })
        .field(Field::text("name").searchable().sortable())
        .field(Field::datetime("created_at").sortable())
        .has_many("products", "category_id")
}
