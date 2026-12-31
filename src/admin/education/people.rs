use crate::admin::kit::{self, open, Access};
use activeadmin::{Field, Resource};

pub(super) fn person(resource: Resource) -> Resource {
    resource
        .title("name")
        .field(kit::name("name").required())
        .field(Field::email("email").unique().searchable().required())
        .field(Field::text("phone"))
        .exportable()
        .importable(&["name", "email", "phone"])
}

pub(super) fn teachers() -> Resource {
    let resource =
        person(table!(teachers, "teachers", "Teachers")).has_many("classes", "teacher_id");
    open(resource, "People", "academic-cap", Access::Setup)
}

pub(super) fn students() -> Resource {
    let resource = person(table!(students, "students", "Students"))
        .field(Field::date("born_on"))
        .has_many("enrollments", "student_id");
    open(resource, "People", "users", Access::Work)
}
