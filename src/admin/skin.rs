//! The look of each panel: `assets/admin/base.*` shared by all, then the
//! panel's own `<name>.css` and `<name>.js`.

/// Gives a panel its stylesheet and script.
macro_rules! skin {
    ($panel:expr, $name:literal) => {
        $panel
            .style(concat!(
                include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/assets/admin/base.css")),
                include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/assets/admin/", $name, ".css")),
            ))
            .script(concat!(
                include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/assets/admin/base.js")),
                include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/assets/admin/", $name, ".js")),
            ))
    };
}
