use super::PATH;
use crate::admin::kit::{self, flow_as, open, step, Access, Done};
use crate::admin::stock::change;
use crate::models::_entities::inventory_levels;
use activeadmin::{Field, Resource, Tone};
use sea_orm::{
    sea_query::{Expr, ExprTrait},
    Condition, DatabaseTransaction,
};

/// Carries out a receipt, issue, transfer or adjustment.
pub(super) fn post(txn: &DatabaseTransaction, id: i64, _was: String) -> Done<'_> {
    Box::pin(async move {
        let kind: String = kit::get(txn, "stock_documents", id, "kind").await?;
        let code: String = kit::get(txn, "stock_documents", id, "code").await?;
        let warehouse: i64 = kit::get(txn, "stock_documents", id, "warehouse_id").await?;
        let variant: i64 = kit::get(txn, "stock_documents", id, "variant_id").await?;
        let quantity: i64 = kit::get(txn, "stock_documents", id, "quantity").await?;
        if quantity == 0 || (quantity < 0 && kind != "adjustment") {
            return Err("the quantity must be more than zero".into());
        }
        let amount = if kind == "issue" || kind == "transfer" {
            -quantity
        } else {
            quantity
        };
        change(txn, warehouse, variant, amount, &kind, &code).await?;
        if kind == "transfer" {
            let target: Option<i64> =
                kit::get(txn, "stock_documents", id, "target_warehouse_id").await?;
            match target {
                Some(target) if target != warehouse => {
                    change(txn, target, variant, quantity, &kind, &code).await?
                }
                _ => return Err("choose another warehouse to move to".into()),
            }
        }
        Ok(())
    })
}

/// One of the four stock documents, told apart by `kind`.
pub(super) fn document(
    key: &str,
    label: &str,
    kind: &'static str,
    prefix: &'static str,
    icon: &str,
) -> Resource {
    let mut resource = table!(stock_documents, key, label)
        .discriminator("kind", kind)
        .title("code")
        .field(Field::text("code").readonly().searchable())
        .field(kit::link("warehouse_id", "warehouses", "name"));
    if kind == "transfer" {
        resource = resource.field(Field::belongs_to(
            "target_warehouse_id",
            "warehouses",
            "name",
        ));
    }
    let mut quantity = Field::number("quantity");
    if kind != "adjustment" {
        quantity = quantity.min(1);
    }
    let resource = resource
        .field(Field::belongs_to("variant_id", "skus", "sku"))
        .field(quantity)
        .field(kit::status(&[
            ("draft", "Draft", Tone::Warning),
            ("posted", "Posted", Tone::Success),
        ]))
        .field(Field::text("note"))
        .before_save(move |mut form| async move {
            if form.before.as_ref().is_some_and(|b| b["status"] != "draft") {
                return Err("A posted document can't change".into());
            }
            if form.is_new() {
                let code = uuid::Uuid::new_v4().simple().to_string()[..8].to_uppercase();
                form.set("code", format!("{prefix}-{code}"));
                form.set("status", "draft");
            }
            Ok(form)
        })
        .authorize_record(|_, _, action, record| async move {
            action != activeadmin::Action::Delete || record["status"] == "draft"
        });
    let resource = flow_as(
        resource,
        PATH,
        "stock_documents",
        key,
        &[step("post", "Post", &["draft"], "posted").then(post)],
    );
    open(resource, "Stock", icon, Access::Work)
}

pub(super) fn inventory() -> Resource {
    let resource = table!(inventory_levels, "inventory_levels", "Inventory")
        .field(kit::link("warehouse_id", "warehouses", "name").readonly())
        .field(Field::belongs_to("variant_id", "skus", "sku").readonly())
        .field(
            Field::number("quantity")
                .readonly()
                .sortable()
                .component("reorder-bar"),
        )
        // The one thing typed here: when to order again.
        .field(Field::number("reorder_at").min(0).sortable())
        .scope("low", "Below the reorder point", || {
            Condition::all().add(
                Expr::col(inventory_levels::Column::Quantity)
                    .lt(Expr::col(inventory_levels::Column::ReorderAt)),
            )
        })
        .count_scopes()
        .exportable();
    open(resource, "Stock", "archive-box", Access::Amend)
}

pub(super) fn transactions() -> Resource {
    table!(
        inventory_transactions,
        "inventory_transactions",
        "Transactions"
    )
    .field(kit::link("warehouse_id", "warehouses", "name"))
    .field(Field::belongs_to("variant_id", "skus", "sku"))
    .field(Field::number("change").sortable())
    .field(Field::text("reason").filterable())
    .field(Field::text("reference").searchable())
    .field(Field::datetime("created_at").sortable().filterable())
    .exportable()
    .group("Stock")
    .icon("heroicon:arrows-right-left")
    // Written by `move_stock` only.
    .authorize(|ctx, pid, action| async move {
        action == activeadmin::Action::Read && crate::admin::role(&ctx, &pid).await.is_some()
    })
}
