//! Six admin panels in one app, one per industry. Each lives under its own
//! path and signs in separately, with the same account.

// First: the other modules use its `table!`.
#[macro_use]
#[rustfmt::skip]
pub mod kit;
#[macro_use]
#[rustfmt::skip]
pub mod skin;
pub mod cms;
pub mod ecommerce;
pub mod education;
pub mod erp;
mod home;
pub mod hr;
pub mod live;
pub mod saas;
pub mod say;
pub mod stock;

use activeadmin::{ActiveAdmin, Context};
use loco_rs::app::AppContext;

use crate::models::users as user_model;

/// What a user may do, the same in every panel.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Role {
    /// Everything.
    Admin,
    /// Daily work: orders and customers.
    Staff,
    /// Look only.
    Viewer,
}

/// Admins are the users listed in `ADMIN_EMAILS` (comma-separated) or with
/// the role `admin`. Anyone without a role is not let in.
pub async fn role(ctx: &Context, pid: &str) -> Option<Role> {
    let user = user_model::Model::find_by_pid(&ctx.db, pid).await.ok()?;
    let listed = std::env::var("ADMIN_EMAILS")
        .unwrap_or_default()
        .split(',')
        .any(|email| email.trim().eq_ignore_ascii_case(&user.email));
    if listed {
        return Some(Role::Admin);
    }
    match user.role.as_deref() {
        Some("admin") => Some(Role::Admin),
        Some("staff") => Some(Role::Staff),
        Some("viewer") => Some(Role::Viewer),
        _ => None,
    }
}

/// Who the history says did something.
pub(crate) async fn user_name(ctx: Context, pid: String) -> Option<String> {
    user_model::Model::find_by_pid(&ctx.db, &pid)
        .await
        .ok()
        .map(|user| user.email)
}

/// Every panel, and the home page that links to them.
pub fn mount(mut router: axum::Router, ctx: &AppContext) -> loco_rs::Result<axum::Router> {
    use activeadmin::Mount;

    for panel in panels() {
        router = panel.mount(router, ctx)?;
    }
    Ok(router.route("/", axum::routing::get(home::page)))
}

pub fn panels() -> Vec<ActiveAdmin> {
    vec![
        ecommerce::panel(),
        saas::panel(),
        hr::panel(),
        cms::panel(),
        erp::panel(),
        education::panel(),
    ]
}
