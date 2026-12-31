use crate::admin::kit::{self, open, Access};
use activeadmin::{Field, Resource, Tone};

pub(super) fn departments() -> Resource {
    let resource = table!(departments, "departments", "Departments")
        .title("name")
        .field(kit::name("name").required())
        .field(Field::belongs_to("parent_id", "departments", "name").optional())
        .tree("parent_id")
        .has_many("employees", "department_id");
    open(resource, "Organization", "building-office", Access::Setup)
}

pub(super) fn positions() -> Resource {
    let resource = table!(positions, "positions", "Positions")
        .title("title")
        .field(kit::name("title").required())
        .field(kit::pick(
            "level",
            &[
                ("junior", "Junior", Tone::Neutral),
                ("senior", "Senior", Tone::Info),
                ("lead", "Lead", Tone::Success),
            ],
        ));
    open(resource, "Organization", "identification", Access::Setup)
}

pub(super) fn documents() -> Resource {
    let resource = table!(employee_documents, "employee_documents", "Documents")
        .field(kit::link("employee_id", "employees", "name"))
        .field(kit::name("title").required())
        .field(Field::file("file"));
    open(resource, "Organization", "paper-clip", Access::Work)
}
