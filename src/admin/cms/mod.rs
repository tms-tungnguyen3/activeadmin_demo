//! Posts, pages, media and publishing.

mod pages;
mod posts;
mod slug;
mod taxonomy;

pub use slug::slugify;
mod dashboard;
mod desk;

use crate::admin::kit;
use activeadmin::ActiveAdmin;

pub(super) const PATH: &str = "/admin-cms";

pub fn panel() -> ActiveAdmin {
    let panel = kit::panel("CMS Admin", PATH, "#d92d20")
        .density(activeadmin::Density::Relaxed)
        .menu(kit::menu(&[
            ("Write", &["posts", "pages", "assets"]),
            ("Review", &["@editorial-desk", "post_comments"]),
            ("Organise", &["post_categories", "tags", "authors"]),
        ]))
        .resource(posts::post_resource())
        .resource(pages::pages())
        .resource(posts::comments())
        .media_library(pages::media(), "file")
        .resource(taxonomy::authors())
        .resource(taxonomy::categories())
        .resource(taxonomy::tags());
    skin!(desk::pages(dashboard::cards(panel)), "cms")
}
