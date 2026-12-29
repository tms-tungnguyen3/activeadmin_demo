use activeadmin::{CustomAction, Field, GridCard, Nested, Notification, Resource, Tone};
use sea_orm::{sea_query::Expr, ColumnTrait, Condition, EntityTrait, QueryFilter};

use crate::models::_entities::{customers, order_items, orders};

const STAGES: &[(&str, &str)] = &[
    ("new", "New"),
    ("packing", "Packing"),
    ("shipped", "Shipped"),
    ("delivered", "Delivered"),
    ("cancelled", "Cancelled"),
];
const TIERS: &[(&str, &str)] = &[("standard", "Standard"), ("silver", "Silver"), ("gold", "Gold")];

pub fn stage_tone(stage: &str) -> Tone {
    match stage {
        "new" => Tone::Info,
        "packing" => Tone::Warning,
        "delivered" => Tone::Success,
        "cancelled" => Tone::Danger,
        _ => Tone::Neutral,
    }
}

pub fn orders() -> Resource {
    let stage = STAGES.iter().fold(
        Field::select("stage", STAGES).required().filterable(),
        |field, (value, _)| field.color(value, stage_tone(value)),
    );
    Resource::new::<orders::Entity, orders::ActiveModel>("orders", "Orders")
        .group("Sales")
        .icon("cart")
        .authorize(super::allowed)
        .title("code")
        .field(Field::text("code").required().searchable().sortable().copyable())
        .field(Field::belongs_to("customer_id", "customers", "name").label("Customer").required().filterable())
        .field(stage)
        .field(Field::money("total_cents").label("Total").currency("USD").sortable().filterable())
        .field(Field::boolean("paid").toggle().filterable())
        .field(Field::datetime("placed_at").label("Placed").sortable().filterable())
        .field(Field::date("deliver_on").label("Delivery").sortable())
        .field(Field::textarea("note").hide_on_index())
        .has_many("order_items", "order_id")
        .nested(Nested::on_form().limit(30))
        .default_sort_desc("placed_at")
        .row_tone(|row| row["stage"].as_str().map(stage_tone))
        .date_hierarchy("placed_at")
        .scope("open", "Open", || Condition::all().add(orders::Column::Stage.is_in(["new", "packing"])))
        .scope("unpaid", "Unpaid", || Condition::all().add(orders::Column::Paid.eq(false)))
        .count_scopes()
        .kanban("stage", |row| GridCard {
            title: row["code"].as_str().unwrap_or_default().to_owned(),
            body: row["total_cents"].as_i64().map(|cents| format!("${}.{:02}", cents / 100, cents % 100)),
            badge: row["paid"].as_bool().map(|paid| if paid { "Paid" } else { "Unpaid" }.to_owned()),
            ..GridCard::default()
        })
        .calendar("deliver_on", None)
        .action(
            CustomAction::with_context("deliver", "Mark delivered", |action| async move {
                let ids: Vec<i64> = action.ids.iter().filter_map(|id| id.to_string().parse().ok()).collect();
                let done = orders::Entity::update_many()
                    .col_expr(orders::Column::Stage, Expr::value("delivered"))
                    .col_expr(orders::Column::Paid, Expr::value(true))
                    .filter(orders::Column::Id.is_in(ids))
                    .exec(&action.ctx.db)
                    .await
                    .map_err(|e| e.to_string())?;
                let notice = Notification::new("Orders delivered")
                    .body(&format!("Orders marked delivered: {}", done.rows_affected));
                super::inbox()
                    .send(&action.ctx, &action.user_pid, notice)
                    .await
                    .map_err(|e| e.to_string())?;
                Ok(format!("Delivered: {}", done.rows_affected))
            })
            .confirm(),
        )
        .exportable()
        .comments(|ctx, pid| async move { super::allowed(ctx, pid, activeadmin::Action::Update).await })
}

pub fn order_items() -> Resource {
    Resource::new::<order_items::Entity, order_items::ActiveModel>("order_items", "Order lines")
        .hide_from_menu()
        .authorize(super::allowed)
        .field(Field::belongs_to("order_id", "orders", "code").label("Order").required())
        .field(Field::belongs_to("product_id", "products", "name").label("Product").required())
        .field(Field::number("quantity").required())
        .field(Field::money("unit_price_cents").label("Unit price").currency("USD").required())
}

pub fn customers() -> Resource {
    Resource::new::<customers::Entity, customers::ActiveModel>("customers", "Customers")
        .group("Sales")
        .icon("users")
        .authorize(super::allowed)
        .title("name")
        .field(Field::file("avatar").accept(&["image/*"]).label("Photo").max_size(1_000_000))
        .field(Field::text("name").required().searchable().sortable())
        .field(Field::email("email").required().searchable())
        .field(Field::text("phone"))
        .field(Field::text("city").searchable().sortable().filterable())
        .field(
            Field::select("tier", TIERS)
                .color("standard", Tone::Neutral)
                .color("silver", Tone::Info)
                .color("gold", Tone::Warning)
                .filterable(),
        )
        .field(Field::location(("latitude", "longitude")).hide_on_index())
        .field(Field::datetime("created_at").label("Joined").sortable().hide_on_form())
        .has_many("orders", "customer_id")
        .has_many("reviews", "customer_id")
        .avatar("avatar")
        .scope("gold", "Gold", || Condition::all().add(customers::Column::Tier.eq("gold")))
        .exportable()
}
