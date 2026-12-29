use activeadmin::{Field, Resource};

use crate::models::_entities::products::{ActiveModel, Entity};

pub fn resource() -> Resource {
    Resource::new::<Entity, ActiveModel>("products", "Products")
        // Everyone let into the panel may do everything here: narrow it as needed.
        .authorize(|_, _, _| async { true })
        .field(Field::text("name").searchable().sortable())
        .field(Field::textarea("description"))
        .field(Field::boolean("active").filterable())
        .field(Field::date("published_on").sortable())
        .field(Field::belongs_to("category_id", "categories", "name").filterable())
        .field(Field::datetime("created_at").sortable())
}
