// sea-orm writes `pub enum Relation {}` for tables with no relations, and
// `cargo loco db entities` rewrites these files, so the allow lives here.
// `unknown_lints` keeps toolchains older than the `empty_enums` lint quiet.
#[allow(unknown_lints, clippy::empty_enums)]
pub mod _entities;
pub mod admin_changes;
pub mod admin_comments;
pub mod admin_locks;
pub mod admin_notifications;
pub mod admin_versions;
pub mod admin_views;
pub mod assets;
pub mod categories;
pub mod customers;
pub mod order_items;
pub mod orders;
pub mod product_tags;
pub mod products;
pub mod reviews;
pub mod tags;
pub mod users;
