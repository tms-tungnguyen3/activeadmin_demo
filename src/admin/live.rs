//! What makes a panel a shared workplace: notices and live updates.

use std::sync::LazyLock;

use activeadmin::{Context, Notification, Notifications, Realtime};
use sea_orm::{ColumnTrait, EntityTrait, QueryFilter};

use crate::models::_entities::{admin_notifications, users};

/// One feed for the six panels.
pub static REALTIME: LazyLock<Realtime> = LazyLock::new(Realtime::new);

pub fn inbox() -> Notifications {
    Notifications::new::<admin_notifications::Entity, admin_notifications::ActiveModel>()
}

/// Tells every admin but the one who did it. A notice that can't be sent is
/// logged: the work it reports is already done.
pub async fn tell_admins(ctx: &Context, actor: &str, title: &str, resource: &str, id: i64) {
    let admins = users::Entity::find()
        .filter(users::Column::Role.eq("admin"))
        .all(&ctx.db)
        .await
        .unwrap_or_default();
    for admin in admins {
        let pid = admin.pid.to_string();
        if pid == actor {
            continue;
        }
        let notice = Notification::new(title).record(resource, id.into());
        if let Err(error) = inbox().send(ctx, &pid, notice).await {
            tracing::error!(%error, "couldn't send a notice");
        }
    }
}
