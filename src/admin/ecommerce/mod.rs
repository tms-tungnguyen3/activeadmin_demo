//! The shop: catalog, customers and orders.

mod categories;
mod customers;
mod dashboard;
mod extras;
mod money;
mod order_items;
mod orders;
mod pages;
mod product_variants;
mod products;

use activeadmin::{Action, ActiveAdmin, Resource};
use serde_json::Value;

use super::{kit, role, Role};

pub const PATH: &str = "/admin-ecommerce";

pub fn panel() -> ActiveAdmin {
    let panel = kit::panel("E-commerce Admin", PATH, "#c4320a")
        .menu(kit::menu(&[
            (
                "Orders",
                &["orders", "@fulfilment", "payments", "shipments", "refunds"],
            ),
            (
                "Catalog",
                &[
                    "products",
                    "product_variants",
                    "categories",
                    "stock_movements",
                    "@stock-report",
                ],
            ),
            ("Customers", &["customers", "reviews", "coupons"]),
        ]))
        .resource(orders::resource())
        .resource(customers::resource())
        .resource(extras::coupons())
        .resource(extras::payments())
        .resource(extras::shipments())
        .resource(extras::refunds())
        .resource(products::resource())
        .resource(product_variants::resource())
        .resource(categories::resource())
        .resource(extras::reviews())
        .resource(extras::stock_movements())
        .resource(order_items::resource());
    skin!(
        pages::pages(dashboard::cards(panel)).view_type("catalog", "Catalog"),
        "ecommerce"
    )
}

/// Staff and viewers may look; only admins change the catalog.
fn catalog(resource: Resource) -> Resource {
    crate::admin::kit::shared(resource)
        .group("Catalog")
        .authorize(|ctx, pid, action| async move {
            match role(&ctx, &pid).await {
                Some(Role::Admin) => true,
                Some(_) => action == Action::Read,
                None => false,
            }
        })
}

/// Staff also create and edit, without deleting.
fn sales(resource: Resource) -> Resource {
    crate::admin::kit::shared(resource)
        .group("Sales")
        .authorize(|ctx, pid, action| async move {
            match role(&ctx, &pid).await {
                Some(Role::Admin) => true,
                Some(Role::Staff) => action != Action::Delete,
                Some(Role::Viewer) => action == Action::Read,
                None => false,
            }
        })
}

/// A number out of JSON, where an ID may also be sent as text.
fn number(value: &Value) -> Option<i64> {
    value
        .as_i64()
        .or_else(|| value.as_str().and_then(|text| text.parse().ok()))
}
