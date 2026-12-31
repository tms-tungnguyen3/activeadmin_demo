use crate::admin::kit::{self, open, Access};
use activeadmin::{Field, Resource};

pub(super) fn skus() -> Resource {
    let resource = table!(product_variants, "skus", "SKUs")
        .title("sku")
        .field(Field::text("sku").searchable().readonly())
        .field(Field::text("size").readonly())
        .field(Field::text("color").readonly())
        .field(kit::vnd("price").readonly())
        .has_many("inventory_levels", "variant_id");
    open(resource, "Catalog", "qr-code", Access::Setup)
}

pub(super) fn warehouse_resource() -> Resource {
    let resource = table!(warehouses, "warehouses", "Warehouses")
        .title("name")
        .field(kit::name("name").unique().required())
        .field(Field::text("city").required())
        .has_many("inventory_levels", "warehouse_id");
    open(resource, "Catalog", "building-storefront", Access::Setup)
}
