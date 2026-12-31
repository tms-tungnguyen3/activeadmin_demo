//! Accounts, plans, subscriptions and billing.

mod accounts;
mod billing;
mod dashboard;
mod invoicing;
mod pages;
mod plans;
mod subscriptions;

pub use invoicing::bill;

use crate::admin::kit;
use activeadmin::ActiveAdmin;

pub(super) const PATH: &str = "/admin-saas";

pub fn panel() -> ActiveAdmin {
    let panel = kit::panel("SaaS Admin", PATH, "#7c3aed")
        .appearance(activeadmin::Appearance::dark().accent("#7c3aed"))
        .resource(accounts::accounts())
        .resource(accounts::methods())
        .resource(accounts::usage())
        .resource(plans::plan_resource())
        .resource(plans::features())
        .resource(subscriptions::subscription_resource())
        .resource(billing::invoices())
        .resource(billing::payments())
        .resource(subscriptions::events());
    skin!(pages::pages(dashboard::cards(panel)), "saas")
}
