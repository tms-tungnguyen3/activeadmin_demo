use super::PATH;
use crate::admin::kit::{self, flow, open, step, Access, Done};
use crate::admin::stock::change;
use crate::models::_entities::purchase_order_items;
use activeadmin::{CustomAction, Field, Id, Nested, Resource, Tone};
use sea_orm::{ColumnTrait, DatabaseTransaction, EntityTrait, QueryFilter, TransactionTrait};

/// Books `units` of one line into the order's warehouse.
async fn take_in(
    txn: &DatabaseTransaction,
    warehouse: i64,
    line: &purchase_order_items::Model,
    units: i64,
    code: &str,
) -> Result<(), String> {
    change(txn, warehouse, line.variant_id, units, "purchase", code).await?;
    let received = vec![("received", (line.received + units).into())];
    kit::update(txn, "purchase_order_items", line.id, received)
        .await
        .map(|_| ())
}

/// Receives some of one line; the order is received once all of them are in.
async fn receive_part(txn: &DatabaseTransaction, id: i64, units: i64) -> Result<(), String> {
    let fail = |e: sea_orm::DbErr| e.to_string();
    let line = purchase_order_items::Entity::find_by_id(id)
        .one(txn)
        .await
        .map_err(fail)?
        .ok_or("no such line")?;
    let order = line.purchase_order_id;
    let status: String = kit::get(txn, "purchase_orders", order, "status").await?;
    if status != "approved" && status != "partial" {
        return Err(format!("This order is {status}"));
    }
    let left = line.quantity - line.received;
    if units < 1 || units > left {
        return Err(format!("only {left} still to come"));
    }
    let code: String = kit::get(txn, "purchase_orders", order, "code").await?;
    let warehouse: i64 = kit::get(txn, "purchase_orders", order, "warehouse_id").await?;
    take_in(txn, warehouse, &line, units, &code).await?;
    let open = purchase_order_items::Entity::find()
        .filter(purchase_order_items::Column::PurchaseOrderId.eq(order))
        .all(txn)
        .await
        .map_err(fail)?
        .iter()
        .any(|l| l.received < l.quantity);
    let status = if open { "partial" } else { "received" };
    kit::update(
        txn,
        "purchase_orders",
        order,
        vec![("status", status.into())],
    )
    .await
    .map(|_| ())
}

fn part_button() -> CustomAction {
    CustomAction::with_input(
        "receive_part",
        "Receive part",
        |ctx, ids, input| async move {
            let units = input["units"].as_i64().unwrap_or(0);
            let txn = ctx.db.begin().await.map_err(|e| e.to_string())?;
            for id in ids.iter().copied().filter_map(Id::as_i64) {
                receive_part(&txn, id, units).await?;
            }
            txn.commit().await.map_err(|e| e.to_string())?;
            Ok(format!("Received {units}"))
        },
    )
    .field(Field::number("units").min(1).required())
}

pub(super) fn receive(txn: &DatabaseTransaction, id: i64, _was: String) -> Done<'_> {
    Box::pin(async move {
        let code: String = kit::get(txn, "purchase_orders", id, "code").await?;
        let warehouse: i64 = kit::get(txn, "purchase_orders", id, "warehouse_id").await?;
        let lines = purchase_order_items::Entity::find()
            .filter(purchase_order_items::Column::PurchaseOrderId.eq(id))
            .all(txn)
            .await
            .map_err(|e| e.to_string())?;
        if lines.is_empty() {
            return Err("This order has no lines".into());
        }
        for line in lines {
            let left = line.quantity - line.received;
            if left > 0 {
                take_in(txn, warehouse, &line, left, &code).await?;
            }
        }
        Ok(())
    })
}

pub(super) fn suppliers() -> Resource {
    let resource = table!(suppliers, "suppliers", "Suppliers")
        .title("name")
        .field(kit::name("name").unique().required())
        .field(Field::email("email"))
        .field(Field::text("phone"))
        .has_many("purchase_orders", "supplier_id")
        .exportable()
        .importable(&["name", "email", "phone"]);
    open(resource, "Purchasing", "truck", Access::Work)
}

pub(super) fn purchase_orders() -> Resource {
    let resource = table!(purchase_orders, "purchase_orders", "Purchase orders")
        .title("code")
        .field(Field::text("code").readonly().searchable())
        .field(kit::link("supplier_id", "suppliers", "name"))
        .field(kit::link("warehouse_id", "warehouses", "name"))
        .field(
            kit::status(&[
                ("draft", "Draft", Tone::Neutral),
                ("submitted", "Submitted", Tone::Warning),
                ("approved", "Approved", Tone::Info),
                ("partial", "Partly received", Tone::Warning),
                ("received", "Received", Tone::Success),
                ("canceled", "Cancelled", Tone::Danger),
            ])
            .component("purchase-steps"),
        )
        .field(kit::vnd("total").readonly())
        .field(Field::textarea("note"))
        .has_many("purchase_order_items", "purchase_order_id")
        .nested(Nested::on_form().limit(50))
        .before_save(|mut form| async move {
            if form.is_new() {
                let code = uuid::Uuid::new_v4().simple().to_string()[..8].to_uppercase();
                form.set("code", format!("PO-{code}"));
                form.set("status", "draft");
                form.set("total", 0);
            }
            Ok(form)
        })
        .kanban("status", |row| activeadmin::GridCard {
            title: row["code"].as_str().unwrap_or_default().to_owned(),
            body: None,
            cover: None,
            badge: None,
        })
        .exportable();
    let resource = flow(
        resource,
        PATH,
        "purchase_orders",
        &[
            step("submit", "Submit", &["draft"], "submitted"),
            step("approve", "Approve", &["submitted"], "approved"),
            step(
                "receive",
                "Receive goods",
                &["approved", "partial"],
                "received",
            )
            .then(receive),
            // The supplier won't send the rest.
            step("close", "Close short", &["partial"], "received"),
            step(
                "cancel",
                "Cancel",
                &["draft", "submitted", "approved"],
                "canceled",
            ),
        ],
    );
    open(
        resource,
        "Purchasing",
        "clipboard-document-list",
        Access::Work,
    )
}

/// Writes the order's total from its lines.
pub(super) async fn retotal(db: &sea_orm::DatabaseConnection, order: i64) -> Result<(), String> {
    let lines = purchase_order_items::Entity::find()
        .filter(purchase_order_items::Column::PurchaseOrderId.eq(order))
        .all(db)
        .await
        .map_err(|e| e.to_string())?;
    let total: i64 = lines.iter().map(|l| l.quantity * l.unit_cost).sum();
    kit::update(db, "purchase_orders", order, vec![("total", total.into())])
        .await
        .map(|_| ())
}

pub(super) fn purchase_items() -> Resource {
    let resource = table!(
        purchase_order_items,
        "purchase_order_items",
        "Purchase lines"
    )
    .field(Field::belongs_to(
        "purchase_order_id",
        "purchase_orders",
        "code",
    ))
    .field(Field::belongs_to("variant_id", "skus", "sku"))
    .field(Field::number("quantity").min(1))
    .field(Field::number("received").readonly())
    .action(part_button())
    .field(kit::vnd("unit_cost"))
    .before_save(|form| async move {
        let order = form
            .values
            .get("purchase_order_id")
            .or_else(|| {
                form.before
                    .as_ref()
                    .and_then(|b| b.get("purchase_order_id"))
            })
            .and_then(|v| v.as_i64().or_else(|| v.as_str()?.parse().ok()));
        // A new order saved with its lines has no ID yet, and is a draft.
        if let Some(order) = order {
            let status: Result<String, _> =
                kit::get(&form.ctx.db, "purchase_orders", order, "status").await;
            if status.is_ok_and(|s| s != "draft") {
                return Err("Only a draft order takes new lines".into());
            }
        }
        Ok(form)
    })
    .after_save(|line| async move {
        match line.record["purchase_order_id"].as_i64() {
            Some(order) => retotal(&line.ctx.db, order).await,
            None => Ok(()),
        }
    })
    .hide_from_menu();
    open(resource, "", "list-bullet", Access::Work)
}
