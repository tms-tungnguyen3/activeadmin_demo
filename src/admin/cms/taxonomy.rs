use super::slug::*;
use crate::admin::kit::{self, open, Access};
use activeadmin::{Field, Resource};

pub(super) fn categories() -> Resource {
    let resource = table!(post_categories, "post_categories", "Categories")
        .title("name")
        .field(kit::name("name").required())
        .field(Field::text("slug").optional().unique())
        .has_many("posts", "category_id")
        .before_save(|mut form| async move {
            let typed = form
                .values
                .get("slug")
                .and_then(|v| v.as_str())
                .unwrap_or("");
            if typed.is_empty() && form.is_new() {
                let name = form
                    .values
                    .get("name")
                    .and_then(|v| v.as_str())
                    .unwrap_or("");
                let slug = slugify(name);
                form.set("slug", slug);
            }
            Ok(form)
        });
    open(resource, "Taxonomy", "folder", Access::Work)
}

pub(super) fn tags() -> Resource {
    let resource = table!(tags, "tags", "Tags")
        .title("name")
        .field(kit::name("name").unique().required());
    open(resource, "Taxonomy", "tag", Access::Work)
}

pub(super) fn authors() -> Resource {
    let resource = table!(authors, "authors", "Authors")
        .title("name")
        .field(kit::name("name").required())
        .field(Field::email("email").unique().required())
        .field(Field::textarea("bio"))
        .has_many("posts", "author_id");
    open(resource, "Content", "user", Access::Work)
}
