//! What the six panels share: who may do what, field shorthands, status
//! workflows, small queries, dashboard cards, staff accounts and a plugin.

use std::{future::Future, pin::Pin, time::Duration};

use activeadmin::{
    Action, ActiveAdmin, Appearance, Card, Change, CustomAction, Field, Id, Plugin, Resource, Tone,
};
use loco_rs::hash::hash_password;
use sea_orm::{
    sea_query::{Alias, Expr, ExprTrait, Func, Query, SimpleExpr},
    ConnectionTrait, DatabaseConnection, DatabaseTransaction, TransactionTrait, TryGetable, Value,
};

use super::{live, role, Role};
use crate::models::_entities::{
    admin_changes, admin_comments, admin_locks, admin_versions, admin_views,
};

/// A resource over the table of the same-named entity module.
macro_rules! table {
    ($module:ident, $name:expr, $label:expr) => {
        activeadmin::Resource::new::<
            crate::models::_entities::$module::Entity,
            crate::models::_entities::$module::ActiveModel,
        >($name, $label)
    };
}

// ---------------------------------------------------------------- access

/// Who may change a resource. Viewers only ever look.
#[derive(Clone, Copy)]
pub enum Access {
    /// Staff create and edit; only admins delete.
    Work,
    /// Staff look; only admins change.
    Setup,
    /// Only admins see it.
    Private,
    /// A look at records kept elsewhere: nobody writes here.
    View,
    /// Rows the system makes: staff and admins edit them, nobody adds or removes.
    Amend,
}

/// Staff talk about a record and hold the one they edit.
pub fn shared(resource: Resource) -> Resource {
    resource
        .comments(|ctx, pid| async move {
            matches!(role(&ctx, &pid).await, Some(Role::Admin | Role::Staff))
        })
        .lockable(Duration::from_secs(300))
}

pub fn open(resource: Resource, group: &str, icon: &str, access: Access) -> Resource {
    // A resource hidden from the menu has no group.
    let resource = match group {
        "" => resource,
        _ => resource.group(group),
    };
    let resource = match access {
        Access::View => resource,
        _ => shared(resource),
    };
    resource
        .icon(format!("heroicon:{icon}"))
        .authorize(move |ctx, pid, action| async move {
            match (role(&ctx, &pid).await, access) {
                (Some(_), Access::View) => action == Action::Read,
                (Some(Role::Admin | Role::Staff), Access::Amend) => {
                    matches!(action, Action::Read | Action::Update)
                }
                (Some(Role::Viewer), Access::Amend) => action == Action::Read,
                (Some(Role::Admin), _) => true,
                (Some(Role::Staff), Access::Work) => action != Action::Delete,
                (Some(Role::Staff), Access::Setup) => action == Action::Read,
                (Some(Role::Viewer), Access::Work | Access::Setup) => action == Action::Read,
                _ => false,
            }
        })
}

pub async fn is_admin(ctx: activeadmin::Context, pid: String) -> bool {
    role(&ctx, &pid).await == Some(Role::Admin)
}

// ---------------------------------------------------------------- fields

pub type Choice = (&'static str, &'static str, Tone);

/// A colored choice the user makes.
pub fn pick(key: &str, choices: &[Choice]) -> Field {
    let options: Vec<(&str, &str)> = choices.iter().map(|c| (c.0, c.1)).collect();
    choices
        .iter()
        .fold(Field::select(key, &options).filterable(), |field, c| {
            field.color(c.0, c.2)
        })
}

/// A colored state that only actions change.
pub fn status(choices: &[Choice]) -> Field {
    pick("status", choices).readonly()
}

pub fn vnd(key: &str) -> Field {
    Field::money(key).currency("VND").min(0).sortable()
}

pub fn link(key: &str, resource: &str, shown: &str) -> Field {
    Field::belongs_to(key, resource, shown).filterable()
}

pub fn name(key: &str) -> Field {
    Field::text(key).searchable().sortable()
}

// ---------------------------------------------------------------- queries

fn alias(name: &str) -> Alias {
    Alias::new(name)
}

fn fail(error: sea_orm::DbErr) -> String {
    error.to_string()
}

/// Adds a row and returns its ID. Columns left out take their defaults.
pub async fn insert<C: ConnectionTrait>(
    db: &C,
    table: &str,
    values: Vec<(&str, Value)>,
) -> Result<i64, String> {
    let mut statement = Query::insert();
    let (columns, values): (Vec<_>, Vec<_>) = values
        .into_iter()
        .map(|(column, value)| (alias(column), SimpleExpr::from(value)))
        .unzip();
    statement
        .into_table(alias(table))
        .columns(columns)
        .values(values)
        .map_err(|e| e.to_string())?;
    statement.returning_col(alias("id"));
    db.query_one(&statement)
        .await
        .map_err(fail)?
        .ok_or("nothing was inserted")?
        .try_get("", "id")
        .map_err(|e| e.to_string())
}

/// Changes one row; says whether it was there.
pub async fn update<C: ConnectionTrait>(
    db: &C,
    table: &str,
    id: i64,
    values: Vec<(&str, SimpleExpr)>,
) -> Result<bool, String> {
    let mut statement = Query::update();
    statement
        .table(alias(table))
        .value(alias("updated_at"), Expr::current_timestamp())
        .and_where(Expr::col(alias("id")).eq(id));
    for (column, value) in values {
        statement.value(alias(column), value);
    }
    let done = db.execute(&statement).await.map_err(fail)?;
    Ok(done.rows_affected() == 1)
}

/// One column of one row.
pub async fn get<T: TryGetable, C: ConnectionTrait>(
    db: &C,
    table: &str,
    id: i64,
    column: &str,
) -> Result<T, String> {
    let mut statement = Query::select();
    statement
        .expr_as(Expr::col(alias(column)), alias("value"))
        .from(alias(table))
        .and_where(Expr::col(alias("id")).eq(id));
    db.query_one(&statement)
        .await
        .map_err(fail)?
        .ok_or_else(|| format!("#{id}: not found"))?
        .try_get("", "value")
        .map_err(|e| e.to_string())
}

/// Rows of `table` where every column has its value.
pub async fn count<C: ConnectionTrait>(
    db: &C,
    table: &str,
    filters: &[(&str, Value)],
) -> Result<i64, String> {
    aggregate(db, table, None, filters).await
}

/// The total of a column over those rows.
pub async fn sum<C: ConnectionTrait>(
    db: &C,
    table: &str,
    column: &str,
    filters: &[(&str, Value)],
) -> Result<i64, String> {
    aggregate(db, table, Some(column), filters).await
}

async fn aggregate<C: ConnectionTrait>(
    db: &C,
    table: &str,
    column: Option<&str>,
    filters: &[(&str, Value)],
) -> Result<i64, String> {
    let mut statement = Query::select();
    let value = match column {
        // Postgres adds whole numbers up as a decimal.
        Some(column) => Func::cast_as(Func::sum(Expr::col(alias(column))), alias("bigint")),
        None => Func::count(Expr::col(alias("id"))),
    };
    statement.expr_as(value, alias("value")).from(alias(table));
    for (column, value) in filters {
        statement.and_where(Expr::col(alias(column)).eq(value.clone()));
    }
    let row = db.query_one(&statement).await.map_err(fail)?;
    Ok(row
        .and_then(|row| row.try_get::<Option<i64>>("", "value").ok().flatten())
        .unwrap_or(0))
}

// ---------------------------------------------------------------- workflow

pub type Done<'a> = Pin<Box<dyn Future<Output = Result<(), String>> + Send + 'a>>;

/// What a step does besides changing the status, in the same transaction.
/// It gets the record's ID and the status it had.
pub type Effect = for<'a> fn(&'a DatabaseTransaction, i64, String) -> Done<'a>;

/// One button of a workflow.
#[derive(Clone, Copy)]
pub struct Step {
    pub key: &'static str,
    pub label: &'static str,
    pub from: &'static [&'static str],
    pub to: &'static str,
    pub effect: Option<Effect>,
}

pub const fn step(
    key: &'static str,
    label: &'static str,
    from: &'static [&'static str],
    to: &'static str,
) -> Step {
    Step {
        key,
        label,
        from,
        to,
        effect: None,
    }
}

impl Step {
    pub const fn then(mut self, effect: Effect) -> Self {
        self.effect = Some(effect);
        self
    }
}

/// Moves one record along, all or nothing. Returns the status it left.
async fn advance(
    db: &DatabaseConnection,
    table: &str,
    id: i64,
    step: Step,
) -> Result<String, String> {
    // Everything goes through the transaction: there may be one connection.
    let txn = db.begin().await.map_err(fail)?;
    let was: String = get(&txn, table, id, "status").await?;
    if !step.from.contains(&was.as_str()) {
        return Err(format!("#{id}: is {was}"));
    }
    update(&txn, table, id, vec![("status", step.to.into())]).await?;
    if let Some(effect) = step.effect {
        effect(&txn, id, was.clone())
            .await
            .map_err(|reason| format!("#{id}: {reason}"))?;
    }
    txn.commit().await.map_err(fail)?;
    Ok(was)
}

fn button(panel: &'static str, table: &'static str, key: &str, step: Step) -> CustomAction {
    let key = key.to_string();
    CustomAction::with_context(step.key, step.label, move |run| {
        let key = key.clone();
        async move {
        let (mut done, mut refused) = (0, Vec::new());
        for id in run.ids.iter().copied().filter_map(Id::as_i64) {
            match advance(&run.ctx.db, table, id, step).await {
                Ok(was) => {
                    done += 1;
                    if matches!(step.to, "submitted" | "pending_review") {
                        let title = format!("{} #{id} is waiting for review", table.replace('_', " "));
                        live::tell_admins(&run.ctx, &run.user_pid, &title, &key, id).await;
                    }
                    let noted = Change::new(&key, id, "update")
                        .panel_path(panel)
                        .by(&run.user_pid)
                        .field("status", was, step.to)
                        .record::<admin_changes::Entity, admin_changes::ActiveModel>(&run.ctx.db)
                        .await;
                    if let Err(error) = noted {
                        tracing::error!(%error, "couldn't write to the admin history");
                    }
                }
                Err(reason) => refused.push(reason),
            }
        }
        if refused.is_empty() {
            Ok(format!("{}: {done}", step.label))
        } else if done == 0 {
            Err(refused.join("; "))
        } else {
            let refused = refused.join("; ");
            Ok(format!(
                "{}: {done}. Left as they were: {refused}",
                step.label
            ))
        }
        }
    })
    .confirm()
}

/// Gives a resource the buttons of its workflow. The resource is named after
/// its table.
pub fn flow(
    resource: Resource,
    panel: &'static str,
    table: &'static str,
    steps: &[Step],
) -> Resource {
    flow_as(resource, panel, table, table, steps)
}

/// The same, for a resource whose key isn't its table: the history is kept
/// under the key.
pub fn flow_as(
    resource: Resource,
    panel: &'static str,
    table: &'static str,
    key: &str,
    steps: &[Step],
) -> Resource {
    steps.iter().fold(resource, |resource, &step| {
        resource.action(button(panel, table, key, step))
    })
}

// ---------------------------------------------------------------- cards

pub fn count_card(
    key: &str,
    label: &str,
    table: &'static str,
    only: Option<(&'static str, &'static str)>,
) -> Card {
    Card::value(key, label, move |ctx| async move {
        let filters: Vec<(&str, Value)> = only.iter().map(|(c, v)| (*c, (*v).into())).collect();
        count(&ctx.db, table, &filters).await
    })
}

pub fn sum_card(
    key: &str,
    label: &str,
    table: &'static str,
    column: &'static str,
    only: Option<(&'static str, &'static str)>,
) -> Card {
    Card::value(key, label, move |ctx| async move {
        let filters: Vec<(&str, Value)> = only.iter().map(|(c, v)| (*c, (*v).into())).collect();
        sum(&ctx.db, table, column, &filters).await
    })
    .format(activeadmin::MetricFormat::Compact)
    .suffix(" ₫")
}

/// How many rows have each value of a column.
/// A choice's label in the reader's language, else the stored value.
pub fn option(ctx: &activeadmin::Context, resource: &str, field: &str, value: &str) -> String {
    let key = format!("resources.{resource}.options.{field}.{value}");
    let text = ctx.t(&key);
    if text == key {
        value.to_owned()
    } else {
        text
    }
}

pub fn share_card(key: &str, label: &str, table: &'static str, column: &'static str) -> Card {
    Card::donut(key, label, move |ctx| async move {
        let mut statement = Query::select();
        statement
            .expr_as(Expr::col(alias(column)), alias("name"))
            .expr_as(Func::count(Expr::col(alias("id"))), alias("value"))
            .from(alias(table))
            .group_by_col(alias(column));
        let rows = ctx.db.query_all(&statement).await.map_err(fail)?;
        rows.iter()
            .map(|row| {
                let name: String = row.try_get("", "name").map_err(|e| e.to_string())?;
                let value: i64 = row.try_get("", "value").map_err(|e| e.to_string())?;
                Ok((option(&ctx, table, column, &name), value as f64))
            })
            .collect()
    })
}

// ---------------------------------------------------------------- panel

/// The accounts that sign in to the panels. Only admins see them.
fn staff() -> Resource {
    let resource = table!(users, "staff", "Staff accounts")
        .title("email")
        .field(name("name").required())
        .field(Field::email("email").unique().searchable())
        .field(pick(
            "role",
            &[
                ("admin", "Admin", Tone::Danger),
                ("staff", "Staff", Tone::Info),
                ("viewer", "Viewer", Tone::Neutral),
            ],
        ))
        .field(Field::password("password", |plain| {
            hash_password(plain).map_err(|e| e.to_string())
        }));
    open(resource, "Settings", "key", staff_access())
}

/// A public demo keeps its accounts as they are.
fn staff_access() -> Access {
    match crate::seed::reset_hours() {
        Some(_) => Access::View,
        None => Access::Private,
    }
}

/// A colored mark beside a stock level, shipped as a plugin would be.
struct StockLevel;

impl Plugin for StockLevel {
    fn name(&self) -> &str {
        "stock-level"
    }

    fn register(&self, panel: ActiveAdmin) -> ActiveAdmin {
        panel.register_field(
            "stock-level",
            include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/assets/admin/stock-level.js")),
        )
    }
}

/// What every panel shares.
pub fn panel(title: &str, path: &str, accent: &str) -> ActiveAdmin {
    let panel = ActiveAdmin::new(title)
        .path(path)
        .locales(&["en", "vi"])
        .appearance(Appearance::auto().accent(accent))
        .history::<admin_changes::Entity, admin_changes::ActiveModel>()
        .versions::<admin_versions::Entity, admin_versions::ActiveModel>()
        .comments::<admin_comments::Entity, admin_comments::ActiveModel>()
        .saved_views::<admin_views::Entity, admin_views::ActiveModel>()
        .locks::<admin_locks::Entity, admin_locks::ActiveModel>()
        .notifications(live::inbox())
        .realtime_with(live::REALTIME.clone())
        .user_name(super::user_name)
        .authorize(|ctx, pid| async move { role(&ctx, &pid).await.is_some() })
        .plugin(StockLevel)
        .resource(staff());
    match crate::seed::prefill() {
        Some(script) => panel.script(&script),
        None => panel,
    }
}
