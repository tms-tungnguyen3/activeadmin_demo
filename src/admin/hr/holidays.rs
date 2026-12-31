//! Days nobody is expected at work.

use std::collections::HashSet;

use activeadmin::{Field, Resource};
use chrono::{Datelike, NaiveDate};
use sea_orm::{ColumnTrait, ConnectionTrait, EntityTrait, QueryFilter};

use crate::admin::kit::{self, open, Access};
use crate::models::_entities::holidays;

/// Monday to Friday, holidays aside, from `from` to `to`.
pub(super) async fn working_days<C: ConnectionTrait>(
    db: &C,
    from: NaiveDate,
    to: NaiveDate,
) -> Result<Vec<NaiveDate>, String> {
    let off: HashSet<NaiveDate> = holidays::Entity::find()
        .filter(holidays::Column::Day.between(from, to))
        .all(db)
        .await
        .map_err(|e| e.to_string())?
        .into_iter()
        .map(|h| h.day)
        .collect();
    Ok(from
        .iter_days()
        .take_while(|day| *day <= to)
        .filter(|day| day.weekday().number_from_monday() <= 5 && !off.contains(day))
        .collect())
}

pub(super) fn resource() -> Resource {
    let resource = table!(holidays, "holidays", "Holidays")
        .title("name")
        .field(Field::date("day").unique().sortable().required())
        .field(kit::name("name").required())
        .calendar("day", None)
        .importable(&["day", "name"]);
    open(resource, "Time", "sun", Access::Setup)
}
