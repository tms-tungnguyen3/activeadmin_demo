//! Warehouses, purchasing and the movement of stock.

mod catalog;
mod dashboard;
mod pages;
mod purchasing;
mod stock;

use crate::admin::kit;
use activeadmin::ActiveAdmin;

pub(super) const PATH: &str = "/admin-erp";

pub fn panel() -> ActiveAdmin {
    let panel = kit::panel("ERP Admin", PATH, "#b54708")
        .density(activeadmin::Density::Tight)
        .menu(kit::menu(&[
            (
                "Stock",
                &[
                    "inventory_levels",
                    "@stock-matrix",
                    "inventory_transactions",
                ],
            ),
            (
                "Movements",
                &["receipts", "issues", "transfers", "adjustments"],
            ),
            ("Purchasing", &["purchase_orders", "suppliers"]),
            ("Master data", &["skus", "warehouses"]),
        ]))
        .resource(purchasing::purchase_orders())
        .resource(purchasing::suppliers())
        .resource(stock::inventory())
        .resource(stock::document(
            "receipts",
            "Goods receipts",
            "receipt",
            "GR",
            "arrow-down-tray",
        ))
        .resource(stock::document(
            "issues",
            "Goods issues",
            "issue",
            "GI",
            "arrow-up-tray",
        ))
        .resource(stock::document(
            "transfers",
            "Transfers",
            "transfer",
            "TR",
            "arrows-right-left",
        ))
        .resource(stock::document(
            "adjustments",
            "Adjustments",
            "adjustment",
            "AD",
            "wrench",
        ))
        .resource(stock::transactions())
        .resource(catalog::skus())
        .resource(catalog::warehouse_resource())
        .resource(purchasing::purchase_items());
    skin!(pages::pages(dashboard::cards(panel)), "erp")
}
