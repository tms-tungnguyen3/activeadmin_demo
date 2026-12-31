use crate::admin::kit::{self, open, Access};
use activeadmin::{Field, Resource, Tone};

pub(super) fn plan_resource() -> Resource {
    let resource = table!(plans, "plans", "Plans")
        .title("name")
        .field(kit::name("name").unique().required())
        .field(kit::vnd("price"))
        .field(kit::pick(
            "interval",
            &[
                ("monthly", "Monthly", Tone::Info),
                ("yearly", "Yearly", Tone::Success),
            ],
        ))
        .field(Field::number("seats").min(1).default(1))
        .field(Field::boolean("active").default(true))
        .has_many("plan_features", "plan_id");
    open(resource, "Billing", "squares-2x2", Access::Setup)
}

pub(super) fn features() -> Resource {
    let resource = table!(plan_features, "plan_features", "Plan features")
        .field(kit::link("plan_id", "plans", "name"))
        .field(kit::name("name").required())
        .field(Field::number("limit_value").min(0));
    open(resource, "Billing", "check-badge", Access::Setup)
}
