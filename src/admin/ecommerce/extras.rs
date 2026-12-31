//! Coupons, payments, shipments, refunds, the stock history and reviews.

use activeadmin::{Field, Resource, Tone};

use super::PATH;
use crate::admin::kit::{self, flow, open, step, Access};

pub fn coupons() -> Resource {
    let resource = table!(coupons, "coupons", "Coupons")
        .title("code")
        .field(kit::name("code").unique().required())
        .field(
            kit::pick(
                "kind",
                &[
                    ("percent", "Percent", Tone::Info),
                    ("fixed", "Fixed amount", Tone::Neutral),
                ],
            )
            .required(),
        )
        .field(Field::number("value").min(0))
        .field(kit::vnd("min_total").default(0))
        .field(Field::date("expires_on").sortable())
        .field(Field::boolean("active").filterable().default(true));
    open(resource, "Sales", "ticket", Access::Setup)
}

pub fn payments() -> Resource {
    let resource = table!(payments, "payments", "Payments")
        .field(kit::link("order_id", "orders", "code"))
        .field(
            kit::pick(
                "method",
                &[
                    ("cod", "Cash on delivery", Tone::Neutral),
                    ("bank", "Bank transfer", Tone::Info),
                    ("card", "Card", Tone::Info),
                    ("momo", "MoMo", Tone::Danger),
                ],
            )
            .required(),
        )
        .field(kit::status(&[
            ("pending", "Pending", Tone::Warning),
            ("paid", "Paid", Tone::Success),
            ("failed", "Failed", Tone::Danger),
            ("refunded", "Refunded", Tone::Neutral),
        ]))
        .field(kit::vnd("amount"))
        .field(Field::text("reference").searchable())
        .field(Field::datetime("paid_at").readonly().sortable())
        .exportable();
    let resource = flow(
        resource,
        PATH,
        "payments",
        &[
            step("paid", "Mark as paid", &["pending", "failed"], "paid").then(|txn, id, _| {
                Box::pin(async move {
                    let now = chrono::Utc::now().fixed_offset();
                    kit::update(txn, "payments", id, vec![("paid_at", now.into())])
                        .await
                        .map(|_| ())
                })
            }),
            step("failed", "Mark as failed", &["pending"], "failed"),
        ],
    );
    open(resource, "Sales", "credit-card", Access::Work)
}

pub fn shipments() -> Resource {
    let resource = table!(shipments, "shipments", "Shipments")
        .field(kit::link("order_id", "orders", "code"))
        .field(Field::text("carrier").required())
        .field(Field::text("tracking").searchable())
        .field(kit::status(&[
            ("preparing", "Preparing", Tone::Warning),
            ("in_transit", "In transit", Tone::Info),
            ("delivered", "Delivered", Tone::Success),
            ("returned", "Returned", Tone::Danger),
        ]))
        .field(Field::datetime("shipped_at").readonly().sortable())
        .field(Field::datetime("delivered_at").readonly());
    let resource = flow(
        resource,
        PATH,
        "shipments",
        &[step(
            "returned",
            "Mark as returned",
            &["in_transit", "delivered"],
            "returned",
        )],
    );
    open(resource, "Sales", "truck", Access::Work)
}

pub fn refunds() -> Resource {
    let resource = table!(refunds, "refunds", "Refunds")
        .field(kit::link("order_id", "orders", "code"))
        .field(kit::vnd("amount"))
        .field(Field::text("reason"))
        .field(kit::status(&[
            ("requested", "Requested", Tone::Warning),
            ("approved", "Approved", Tone::Info),
            ("paid", "Paid", Tone::Success),
            ("rejected", "Rejected", Tone::Danger),
        ]))
        .field(Field::datetime("created_at").readonly().sortable());
    let resource = flow(
        resource,
        PATH,
        "refunds",
        &[
            step("approve", "Approve", &["requested"], "approved"),
            step("pay", "Mark as paid", &["approved"], "paid")
                .then(|txn, id, _| Box::pin(async move { super::money::refunded(txn, id).await })),
            step("reject", "Reject", &["requested", "approved"], "rejected"),
        ],
    );
    open(resource, "Sales", "arrow-uturn-left", Access::Work)
}

/// The history of the stock: every sale, return and delivery.
pub fn stock_movements() -> Resource {
    let resource = table!(stock_movements, "stock_movements", "Inventory")
        .field(kit::link("variant_id", "product_variants", "sku").readonly())
        .field(Field::number("change").readonly().sortable())
        .field(Field::text("reason").readonly().filterable())
        .field(Field::text("reference").readonly().searchable())
        .field(Field::datetime("created_at").readonly().sortable())
        .exportable()
        .group("Catalog")
        .icon("heroicon:arrows-right-left")
        // Written by the workflows only.
        .authorize(|ctx, pid, action| async move {
            action == activeadmin::Action::Read && crate::admin::role(&ctx, &pid).await.is_some()
        });
    resource
}

pub fn reviews() -> Resource {
    let resource = table!(reviews, "reviews", "Reviews")
        .field(kit::link("product_id", "products", "name"))
        .field(kit::link("customer_id", "customers", "name"))
        .field(Field::stars("rating").sortable())
        .field(Field::textarea("body"))
        .field(kit::status(&[
            ("pending", "Pending", Tone::Warning),
            ("approved", "Approved", Tone::Success),
            ("rejected", "Rejected", Tone::Danger),
        ]));
    let resource = flow(
        resource,
        PATH,
        "reviews",
        &[
            step("approve", "Approve", &["pending", "rejected"], "approved"),
            step("reject", "Reject", &["pending", "approved"], "rejected"),
        ],
    );
    open(resource, "Catalog", "star", Access::Work)
}
