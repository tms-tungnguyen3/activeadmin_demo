//! Courses, classes, enrollment, grades and tuition.

mod classes;
mod curriculum;
mod dashboard;
mod enrollments;
mod pages;
mod people;
mod results;

use crate::admin::kit;
use activeadmin::ActiveAdmin;

pub(super) const PATH: &str = "/admin-education";

pub fn panel() -> ActiveAdmin {
    let panel = kit::panel("Education Admin", PATH, "#1570ef")
        .menu(kit::menu(&[
            (
                "Schedule",
                &["@timetable", "class_schedules", "attendance_records"],
            ),
            ("Students", &["students", "enrollments", "tuition_payments"]),
            (
                "Teaching",
                &["classes", "courses", "subjects", "semesters", "teachers"],
            ),
            (
                "Results",
                &["exams", "grades", "@gradebook", "certificates"],
            ),
        ]))
        .resource(people::students())
        .resource(people::teachers())
        .resource(curriculum::courses_resource())
        .resource(curriculum::subjects())
        .resource(curriculum::semesters())
        .resource(classes::classes_resource())
        .resource(classes::schedules())
        .resource(enrollments::enrollments_resource())
        .resource(classes::attendance_resource())
        .resource(results::exams())
        .resource(results::grades_resource())
        .resource(results::certificates())
        .resource(enrollments::tuition());
    skin!(pages::pages(dashboard::cards(panel)), "education")
}
