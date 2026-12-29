#![allow(elided_lifetimes_in_paths)]
#![allow(clippy::wildcard_imports)]
pub use sea_orm_migration::prelude::*;
mod m20220101_000001_users;
mod m20261229_000001_shop;

mod m20261229_034052_admin_changes;
mod m20261229_034244_admin_views;
mod m20261229_034454_admin_locks;
mod m20261229_034454_admin_locks_unique;
mod m20261229_034701_admin_versions;
pub struct Migrator;

#[async_trait::async_trait]
impl MigratorTrait for Migrator {
    fn migrations() -> Vec<Box<dyn MigrationTrait>> {
        vec![
            Box::new(m20220101_000001_users::Migration),
            Box::new(m20261229_000001_shop::Migration),
            Box::new(m20261229_034052_admin_changes::Migration),
            Box::new(m20261229_034244_admin_views::Migration),
            Box::new(m20261229_034454_admin_locks::Migration),
            Box::new(m20261229_034454_admin_locks_unique::Migration),
            Box::new(m20261229_034701_admin_versions::Migration),
            // inject-above (do not remove this comment)
        ]
    }
}
