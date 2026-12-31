//! Tables written as a list: `"name:type"`, one per column.
//!
//! `s` text, `t` long text, `i` whole number (default 0), `f` yes/no,
//! `d` date, `at` time, `j` JSON. A trailing `?` allows NULL, `!` is unique,
//! `=value` is a text default. `>table` points at another table's `id`.

use sea_orm_migration::prelude::*;

fn name(name: &str) -> Alias {
    Alias::new(name)
}

fn column(spec: &str) -> (ColumnDef, Option<(String, String)>) {
    let (column, kind) = spec.split_once(':').expect("name:type");
    let (kind, default) = match kind.split_once('=') {
        Some((kind, default)) => (kind, Some(default)),
        None => (kind, None),
    };
    let optional = kind.ends_with('?');
    let unique = kind.ends_with('!');
    let kind = kind.trim_end_matches(['?', '!']);
    let mut definition = ColumnDef::new(name(column));
    let mut target = None;
    if let Some(table) = kind.strip_prefix('>') {
        definition.integer();
        target = Some((column.to_string(), table.to_string()));
    } else {
        match kind {
            "s" => definition.string(),
            "t" => definition.text(),
            "i" if optional => definition.big_integer(),
            "i" => definition.big_integer().default(0),
            "f" => definition.boolean().default(false),
            "d" => definition.date(),
            "at" => definition.timestamp_with_time_zone(),
            "j" => definition.json(),
            other => panic!("unknown column type {other}"),
        };
    }
    if !optional {
        definition.not_null();
    }
    if unique {
        definition.unique_key();
    }
    if let Some(default) = default {
        definition.default(default);
    }
    (definition, target)
}

/// A new table with `id`, `created_at`, `updated_at` and `columns`.
pub async fn create(m: &SchemaManager<'_>, table: &str, columns: &[&str]) -> Result<(), DbErr> {
    let stamp = |column: &str| {
        ColumnDef::new(name(column))
            .timestamp_with_time_zone()
            .not_null()
            .default(Expr::current_timestamp())
            .take()
    };
    let mut statement = Table::create();
    statement
        .table(name(table))
        .col(
            ColumnDef::new(name("id"))
                .integer()
                .not_null()
                .auto_increment()
                .primary_key(),
        )
        .col(stamp("created_at"))
        .col(stamp("updated_at"));
    for spec in columns {
        let (mut definition, target) = column(spec);
        statement.col(&mut definition);
        if let Some((column, target)) = target {
            statement.foreign_key(
                ForeignKey::create()
                    .from(name(table), name(&column))
                    .to(name(&target), name("id"))
                    .on_delete(ForeignKeyAction::Restrict),
            );
        }
    }
    m.create_table(statement).await
}

/// Adds a column to a table that exists.
pub async fn add(m: &SchemaManager<'_>, table: &str, spec: &str) -> Result<(), DbErr> {
    let (definition, _) = column(spec);
    m.alter_table(
        Table::alter()
            .table(name(table))
            .add_column(definition)
            .take(),
    )
    .await
}
