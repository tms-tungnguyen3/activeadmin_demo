use super::billing::*;
use crate::admin::kit::{self, open, Access};
use activeadmin::{Field, Resource, Tone};

pub(super) fn accounts() -> Resource {
    let resource = table!(accounts, "accounts", "Users")
        .title("name")
        .field(kit::name("name").required())
        .field(Field::email("email").unique().searchable().required())
        .field(kit::name("company"))
        .field(
            kit::pick(
                "status",
                &[
                    ("active", "Active", Tone::Success),
                    ("suspended", "Suspended", Tone::Danger),
                ],
            )
            .default("active"),
        )
        .has_many("subscriptions", "account_id")
        .has_many("payment_methods", "account_id")
        .has_many("usage_metrics", "account_id")
        .exportable()
        .importable(&["name", "email", "company"]);
    open(resource, "Customers", "users", Access::Work)
}

pub(super) fn methods() -> Resource {
    let resource = table!(payment_methods, "payment_methods", "Payment methods")
        .field(kit::link("account_id", "accounts", "name"))
        .field(kit::pick(
            "kind",
            &[
                ("card", "Card", Tone::Info),
                ("bank", "Bank", Tone::Neutral),
            ],
        ))
        // A label such as "Visa ··4242"; never a card number.
        .field(Field::text("label").required())
        .field(Field::boolean("primary_method"));
    open(resource, "Customers", "credit-card", Access::Work)
}

pub(super) fn usage() -> Resource {
    let resource = table!(usage_metrics, "usage_metrics", "Usage")
        .field(kit::link("account_id", "accounts", "name"))
        .field(Field::text("metric").filterable())
        .field(Field::number("amount").sortable())
        .field(Field::date("measured_on").sortable());
    read_only(resource, "Customers", "chart-bar")
}
