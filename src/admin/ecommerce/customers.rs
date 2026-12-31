use activeadmin::{Field, Resource};

use crate::models::_entities::customers::{ActiveModel, Entity};

pub fn resource() -> Resource {
    Resource::new::<Entity, ActiveModel>("customers", "Customers")
        .title("name")
        .field(Field::text("name").searchable().sortable())
        .field(Field::email("email").unique().searchable())
        .field(Field::text("phone").searchable())
        .field(Field::text("address"))
        .field(Field::datetime("created_at").readonly().sortable())
        .has_many("orders", "customer_id")
        .exportable()
        .importable(&["name", "email", "phone", "address"])
        .icon("heroicon:users")
        .with(super::sales)
}
