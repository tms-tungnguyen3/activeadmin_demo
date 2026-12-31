use crate::admin::kit::{self, open, Access};
use activeadmin::{Field, Resource};

pub(super) fn fail(error: sea_orm::DbErr) -> String {
    error.to_string()
}

pub(super) fn courses_resource() -> Resource {
    let resource = table!(courses, "courses", "Courses")
        .title("name")
        .field(kit::name("code").unique().required())
        .field(kit::name("name").required())
        .field(kit::vnd("fee"))
        .field(Field::boolean("active").default(true).filterable())
        .has_many("subjects", "course_id")
        .has_many("classes", "course_id")
        .exportable();
    open(resource, "Curriculum", "book-open", Access::Setup)
}

pub(super) fn subjects() -> Resource {
    let resource = table!(subjects, "subjects", "Subjects")
        .title("name")
        .field(kit::name("name").unique().required())
        .field(kit::link("course_id", "courses", "name"));
    open(resource, "Curriculum", "bookmark", Access::Setup)
}

pub(super) fn semesters() -> Resource {
    let resource = table!(semesters, "semesters", "Semesters")
        .title("name")
        .field(kit::name("name").unique().required())
        .field(Field::date("starts_on").required().sortable())
        .field(Field::date("ends_on").required());
    open(resource, "Curriculum", "calendar", Access::Setup)
}
