//! The panel at `/admin`: one file per resource.

mod catalog;
mod dashboard;
mod products;
mod sales;

use activeadmin::{ActiveAdmin, Appearance, Context, Notifications, Realtime};
use std::sync::LazyLock;

use crate::models::_entities::{
    admin_changes, admin_comments, admin_locks, admin_notifications, admin_versions, admin_views,
};
use crate::models::users;

/// Signs in with full rights.
pub const ADMIN_EMAIL: &str = "admin@example.com";
/// Signs in and may only look.
pub const VIEWER_EMAIL: &str = "viewer@example.com";

static REALTIME: LazyLock<Realtime> = LazyLock::new(Realtime::new);

pub fn inbox() -> Notifications {
    Notifications::new::<admin_notifications::Entity, admin_notifications::ActiveModel>()
}

/// The look, from `DEMO_THEME`: `tailadmin` unless set, `shadcn`, or `default`
/// for the panel's own.
fn style() -> String {
    let theme = match std::env::var("DEMO_THEME").as_deref() {
        Ok("shadcn") => include_str!("themes/shadcn.css"),
        Ok("default") => "",
        _ => include_str!("themes/tailadmin.css"),
    };
    // The theme first: its `@import` has to open the stylesheet.
    format!("{theme}\n{}", include_str!("panel.css"))
}

pub fn active_admin() -> ActiveAdmin {
    let admin = ActiveAdmin::new("Lumen Store")
        .appearance(Appearance::auto().accent("#4f46e5"))
        .locales(&["en", "vi"])
        .style(&style())
        .resource(products::resource())
        .resource(catalog::categories())
        .resource(catalog::tags())
        .resource(sales::orders())
        .resource(sales::order_items())
        .resource(sales::customers())
        .resource(products::reviews())
        .media_library(catalog::assets(), "file")
        .history::<admin_changes::Entity, admin_changes::ActiveModel>()
        .comments::<admin_comments::Entity, admin_comments::ActiveModel>()
        .saved_views::<admin_views::Entity, admin_views::ActiveModel>()
        .locks::<admin_locks::Entity, admin_locks::ActiveModel>()
        .versions::<admin_versions::Entity, admin_versions::ActiveModel>()
        .notifications(inbox())
        .realtime_with(REALTIME.clone())
        .user_name(user_name)
        .authorize(is_staff);
    dashboard::register(admin)
}

async fn email_of(ctx: &Context, pid: &str) -> Option<String> {
    users::Model::find_by_pid(&ctx.db, pid)
        .await
        .ok()
        .map(|user| user.email)
}

/// Only the two demo accounts get in.
async fn is_staff(ctx: Context, pid: String) -> bool {
    matches!(
        email_of(&ctx, &pid).await.as_deref(),
        Some(ADMIN_EMAIL | VIEWER_EMAIL)
    )
}

/// The admin may do everything, the viewer only read.
pub async fn allowed(ctx: Context, pid: String, action: activeadmin::Action) -> bool {
    match email_of(&ctx, &pid).await.as_deref() {
        Some(ADMIN_EMAIL) => true,
        Some(VIEWER_EMAIL) => action == activeadmin::Action::Read,
        _ => false,
    }
}

async fn user_name(ctx: Context, pid: String) -> Option<String> {
    users::Model::find_by_pid(&ctx.db, &pid)
        .await
        .ok()
        .map(|user| user.name)
}
