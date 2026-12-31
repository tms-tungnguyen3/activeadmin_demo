//! People, attendance, leave and pay.

mod attendance;
mod dashboard;
mod employees;
mod holidays;
mod leave;
mod organization;
mod pages;
mod pay;

use crate::admin::kit;
use activeadmin::ActiveAdmin;

pub(super) const PATH: &str = "/admin-hr";

pub fn panel() -> ActiveAdmin {
    let panel = kit::panel("HR Admin", PATH, "#0d9488")
        .resource(employees::employee_resource())
        .resource(organization::departments())
        .resource(organization::positions())
        .resource(employees::contract_resource())
        .resource(organization::documents())
        .resource(attendance::attendance_resource())
        .resource(leave::leave_resource())
        .resource(attendance::schedules())
        .resource(pay::payroll_resource())
        .resource(pay::reviews())
        .resource(holidays::resource());
    skin!(
        pages::pages(dashboard::cards(panel)).view_type("directory", "Directory"),
        "hr"
    )
}
