use super::posts::*;
use super::slug::*;
use crate::admin::kit::{self, open, Access};
use activeadmin::{Field, Resource};

pub(super) fn pages() -> Resource {
    let resource = table!(pages, "pages", "Pages")
        .title("title")
        .field(kit::name("title").required())
        .field(Field::text("slug").optional().unique())
        .field(Field::rich_text("body"))
        .field(kit::status(&STATUS[..2]).filterable())
        .field(Field::datetime("updated_at").readonly().sortable())
        .versions(20);
    let resource = titled(resource);
    open(resource, "Content", "document", Access::Work)
}

pub(super) fn media() -> Resource {
    let resource = table!(assets, "assets", "Media")
        .title("title")
        .field(kit::name("title").required())
        .field(Field::file("file").required());
    open(resource, "Content", "photo", Access::Work)
}
