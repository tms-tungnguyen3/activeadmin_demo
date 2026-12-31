use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

fn name(name: &str) -> Alias {
    Alias::new(name)
}

/// A new table with `id`, `created_at` and `updated_at`.
fn table(table: &str) -> TableCreateStatement {
    let stamp = |column: &str| {
        ColumnDef::new(name(column))
            .timestamp_with_time_zone()
            .not_null()
            .default(Expr::current_timestamp())
            .take()
    };
    Table::create()
        .table(name(table))
        .col(
            ColumnDef::new(name("id"))
                .integer()
                .not_null()
                .auto_increment()
                .primary_key(),
        )
        .col(stamp("created_at"))
        .col(stamp("updated_at"))
        .take()
}

fn text(column: &str) -> ColumnDef {
    ColumnDef::new(name(column)).string().not_null().take()
}

fn optional(column: &str) -> ColumnDef {
    ColumnDef::new(name(column)).string().null().take()
}

/// A count, or money in dong.
fn number(column: &str) -> ColumnDef {
    ColumnDef::new(name(column))
        .big_integer()
        .not_null()
        .default(0)
        .take()
}

fn reference(column: &str) -> ColumnDef {
    ColumnDef::new(name(column)).integer().not_null().take()
}

fn foreign_key(
    from: &str,
    column: &str,
    to: &str,
    on_delete: ForeignKeyAction,
) -> ForeignKeyCreateStatement {
    ForeignKey::create()
        .from(name(from), name(column))
        .to(name(to), name("id"))
        .on_delete(on_delete)
        .take()
}

/// Columns added to tables that already exist. SQLite takes one at a time.
const ADDED: [(&str, &str); 3] = [
    ("categories", "parent_id"),
    ("products", "image"),
    ("users", "role"),
];

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, m: &SchemaManager) -> Result<(), DbErr> {
        for (table, column) in ADDED {
            let mut definition = ColumnDef::new(name(column));
            if column == "parent_id" {
                definition.integer().null();
            } else {
                definition.string().null();
            }
            m.alter_table(
                Table::alter()
                    .table(name(table))
                    .add_column(definition)
                    .take(),
            )
            .await?;
        }

        m.create_table(
            table("customers")
                .col(text("name"))
                .col(text("email").unique_key())
                .col(optional("phone"))
                .col(optional("address"))
                .take(),
        )
        .await?;

        m.create_table(
            table("product_variants")
                .col(reference("product_id"))
                .col(text("sku").unique_key())
                .col(optional("size"))
                .col(optional("color"))
                .col(number("price"))
                .col(number("stock"))
                .foreign_key(&mut foreign_key(
                    "product_variants",
                    "product_id",
                    "products",
                    ForeignKeyAction::Cascade,
                ))
                .take(),
        )
        .await?;

        m.create_table(
            table("orders")
                .col(text("code").unique_key())
                .col(reference("customer_id"))
                .col(text("status"))
                .col(
                    ColumnDef::new(name("ordered_at"))
                        .timestamp_with_time_zone()
                        .not_null()
                        .default(Expr::current_timestamp()),
                )
                .col(number("discount"))
                .col(number("subtotal"))
                .col(number("tax"))
                .col(number("total"))
                .col(ColumnDef::new(name("note")).text().null())
                .foreign_key(&mut foreign_key(
                    "orders",
                    "customer_id",
                    "customers",
                    ForeignKeyAction::Restrict,
                ))
                .take(),
        )
        .await?;

        m.create_table(
            table("order_items")
                .col(reference("order_id"))
                .col(reference("variant_id"))
                .col(number("quantity"))
                .col(number("unit_price"))
                .col(number("line_total"))
                .foreign_key(&mut foreign_key(
                    "order_items",
                    "order_id",
                    "orders",
                    ForeignKeyAction::Cascade,
                ))
                .foreign_key(&mut foreign_key(
                    "order_items",
                    "variant_id",
                    "product_variants",
                    ForeignKeyAction::Restrict,
                ))
                .take(),
        )
        .await
    }

    async fn down(&self, m: &SchemaManager) -> Result<(), DbErr> {
        for table in ["order_items", "orders", "product_variants", "customers"] {
            m.drop_table(Table::drop().table(name(table)).take())
                .await?;
        }
        for (table, column) in ADDED {
            m.alter_table(
                Table::alter()
                    .table(name(table))
                    .drop_column(name(column))
                    .take(),
            )
            .await?;
        }
        Ok(())
    }
}
