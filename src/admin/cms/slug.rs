use activeadmin::Resource;

/// `Xin chào, Đà Nẵng!` becomes `xin-chao-da-nang`.
pub fn slugify(text: &str) -> String {
    const MARKED: &[(&str, char)] = &[
        ("àáạảãâầấậẩẫăằắặẳẵ", 'a'),
        ("èéẹẻẽêềếệểễ", 'e'),
        ("ìíịỉĩ", 'i'),
        ("òóọỏõôồốộổỗơờớợởỡ", 'o'),
        ("ùúụủũưừứựửữ", 'u'),
        ("ỳýỵỷỹ", 'y'),
        ("đ", 'd'),
    ];
    let plain: String = text
        .to_lowercase()
        .chars()
        .map(|c| {
            MARKED
                .iter()
                .find(|(marked, _)| marked.contains(c))
                .map_or(c, |(_, plain)| *plain)
        })
        .collect();
    plain
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|word| !word.is_empty())
        .collect::<Vec<_>>()
        .join("-")
}

/// Fills an empty slug from the title, and starts new records as drafts.
pub(super) fn titled(resource: Resource) -> Resource {
    resource.before_save(|mut form| async move {
        let typed = form
            .values
            .get("slug")
            .and_then(|v| v.as_str())
            .unwrap_or("");
        let title = form
            .values
            .get("title")
            .and_then(|v| v.as_str())
            .unwrap_or("");
        if typed.is_empty() && form.is_new() {
            let slug = slugify(title);
            form.set("slug", slug);
        }
        if form.is_new() {
            form.set("status", "draft");
        }
        Ok(form)
    })
}

#[cfg(test)]
mod tests {
    #[test]
    fn slugs_drop_vietnamese_marks() {
        assert_eq!(super::slugify("Xin chào, Đà Nẵng!"), "xin-chao-da-nang");
    }
}
