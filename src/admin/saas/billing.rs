use super::subscriptions::*;
use super::PATH;
use crate::admin::kit::{self, flow, open, step, Access, Done};
use crate::models::_entities::saas_invoices;
use activeadmin::{Field, Resource, Tone};
use chrono::Utc;
use sea_orm::{ColumnTrait, Condition, DatabaseTransaction};

/// Records the payment and brings the subscription back up to date.
pub(super) fn paid(txn: &DatabaseTransaction, id: i64, _was: String) -> Done<'_> {
    Box::pin(async move {
        let amount: i64 = kit::get(txn, "saas_invoices", id, "amount").await?;
        let now = Utc::now().fixed_offset();
        kit::update(txn, "saas_invoices", id, vec![("paid_at", now.into())]).await?;
        kit::insert(
            txn,
            "saas_payments",
            vec![("invoice_id", id.into()), ("amount", amount.into())],
        )
        .await?;
        let subscription: i64 = kit::get(txn, "saas_invoices", id, "subscription_id").await?;
        let status: String = kit::get(txn, "subscriptions", subscription, "status").await?;
        if status == "past_due" {
            kit::update(
                txn,
                "subscriptions",
                subscription,
                vec![("status", "active".into())],
            )
            .await?;
        }
        Ok(())
    })
}

pub(super) fn failed(txn: &DatabaseTransaction, id: i64, _was: String) -> Done<'_> {
    Box::pin(async move {
        let amount: i64 = kit::get(txn, "saas_invoices", id, "amount").await?;
        kit::insert(
            txn,
            "saas_payments",
            vec![
                ("invoice_id", id.into()),
                ("amount", amount.into()),
                ("status", "failed".into()),
            ],
        )
        .await?;
        let subscription: i64 = kit::get(txn, "saas_invoices", id, "subscription_id").await?;
        kit::update(
            txn,
            "subscriptions",
            subscription,
            vec![("status", "past_due".into())],
        )
        .await?;
        note(txn, subscription, "payment_failed", "invoice unpaid").await
    })
}

pub(super) fn invoices() -> Resource {
    let resource = table!(saas_invoices, "saas_invoices", "Invoices")
        .title("number")
        .field(Field::text("number").readonly().searchable().sortable())
        .field(Field::belongs_to("subscription_id", "subscriptions", "id"))
        .field(kit::vnd("amount"))
        .field(kit::status(&[
            ("open", "Open", Tone::Warning),
            ("paid", "Paid", Tone::Success),
            ("failed", "Failed", Tone::Danger),
            ("void", "Void", Tone::Neutral),
        ]))
        .field(Field::date("due_on").sortable())
        .field(Field::datetime("paid_at").readonly())
        .before_save(|mut form| async move {
            if form.is_new() {
                let number = uuid::Uuid::new_v4().simple().to_string()[..8].to_uppercase();
                form.set("number", format!("INV-{number}"));
                form.set("status", "open");
            }
            Ok(form)
        })
        .scope("unpaid", "Unpaid", || {
            Condition::all().add(saas_invoices::Column::Status.is_in(["open", "failed"]))
        })
        .count_scopes()
        .has_many("saas_payments", "invoice_id")
        .exportable();
    let resource = flow(
        resource,
        PATH,
        "saas_invoices",
        &[
            step("paid", "Mark invoice paid", &["open", "failed"], "paid").then(paid),
            step("failed", "Record failed payment", &["open"], "failed").then(failed),
            step("void", "Void", &["open", "failed"], "void"),
        ],
    );
    open(resource, "Billing", "document-text", Access::Work)
}

pub(super) fn read_only(resource: Resource, group: &str, icon: &str) -> Resource {
    resource
        .group(group)
        .icon(format!("heroicon:{icon}"))
        .authorize(|ctx, pid, action| async move {
            action == activeadmin::Action::Read && crate::admin::role(&ctx, &pid).await.is_some()
        })
        .exportable()
}

pub(super) fn payments() -> Resource {
    let resource = table!(saas_payments, "saas_payments", "Payments")
        .field(Field::belongs_to("invoice_id", "saas_invoices", "number"))
        .field(kit::vnd("amount"))
        .field(kit::status(&[
            ("succeeded", "Succeeded", Tone::Success),
            ("failed", "Failed", Tone::Danger),
        ]))
        .field(Field::datetime("created_at").readonly().sortable());
    read_only(resource, "Billing", "banknotes")
}
