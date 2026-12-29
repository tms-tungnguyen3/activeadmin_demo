//! The admin at `/admin`. One file per resource.

mod categories;
mod products;

use activeadmin::{ActiveAdmin, Context};

use crate::models::_entities::admin_changes;
use crate::models::users as user_model;

pub fn active_admin() -> ActiveAdmin {
    ActiveAdmin::new("Admin")
        .resource(categories::resource())
        .resource(products::resource())
        .history::<admin_changes::Entity, admin_changes::ActiveModel>()
        .user_name(user_name)
        .authorize(is_admin)
}

/// Admins are the users whose email is listed in `ADMIN_EMAILS`
/// (comma-separated).
async fn is_admin(ctx: Context, pid: String) -> bool {
    let Ok(user) = user_model::Model::find_by_pid(&ctx.db, &pid).await else {
        return false;
    };
    std::env::var("ADMIN_EMAILS")
        .unwrap_or_default()
        .split(',')
        .any(|email| email.trim().eq_ignore_ascii_case(&user.email))
}

/// Who the history says did something.
async fn user_name(ctx: Context, pid: String) -> Option<String> {
    crate::models::users::Model::find_by_pid(&ctx.db, &pid)
        .await
        .ok()
        .map(|user| user.email)
}
