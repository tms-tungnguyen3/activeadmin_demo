#![allow(elided_lifetimes_in_paths)]
#![allow(clippy::wildcard_imports)]
pub use sea_orm_migration::prelude::*;
mod m20220101_000001_users;

mod m20261228_044433_categories;
mod m20261228_044621_products;
mod m20261228_044809_admin_changes;
mod m20261231_000001_ecommerce;
mod m20261231_000002_demo_tables;
mod m20261231_000003_credit_and_receipts;
mod m20261231_000004_holidays;
mod m20261231_000005_wide_ids;
mod m20261231_000006_collaboration;
mod spec;
pub struct Migrator;

#[async_trait::async_trait]
impl MigratorTrait for Migrator {
    fn migrations() -> Vec<Box<dyn MigrationTrait>> {
        vec![
            Box::new(m20220101_000001_users::Migration),
            Box::new(m20261228_044433_categories::Migration),
            Box::new(m20261228_044621_products::Migration),
            Box::new(m20261228_044809_admin_changes::Migration),
            Box::new(m20261231_000001_ecommerce::Migration),
            Box::new(m20261231_000002_demo_tables::Migration),
            Box::new(m20261231_000003_credit_and_receipts::Migration),
            Box::new(m20261231_000004_holidays::Migration),
            Box::new(m20261231_000005_wide_ids::Migration),
            Box::new(m20261231_000006_collaboration::Migration),
            // inject-above (do not remove this comment)
        ]
    }
}
