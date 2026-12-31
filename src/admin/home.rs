//! The page at `/`: one tile for each panel.

use axum::response::Html;

pub async fn page() -> Html<String> {
    // A public demo says how to get in.
    let sign_in = crate::seed::reset_hours().map_or_else(String::new, |hours| {
        let password = crate::seed::password()
            .replace('&', "&amp;")
            .replace('<', "&lt;");
        let [admin, staff, viewer] = crate::seed::ACCOUNTS;
        format!(
            "<p>Sign in as <b>{admin}</b> (everything), <b>{staff}</b> or \
             <b>{viewer}</b> (look only), password <b>{password}</b>. \
             The data is put back every {hours} hours.</p>"
        )
    });
    let tiles: String = [
        (
            "shop",
            "E-commerce",
            "/admin-ecommerce",
            "Catalog, orders, payments",
        ),
        (
            "saas",
            "SaaS",
            "/admin-saas",
            "Plans, subscriptions, billing",
        ),
        ("hr", "HR", "/admin-hr", "Employees, attendance, leave"),
        ("cms", "CMS", "/admin-cms", "Posts, media, publishing"),
        ("erp", "ERP", "/admin-erp", "Warehouses, purchasing, stock"),
        (
            "edu",
            "Education",
            "/admin-education",
            "Classes, enrollments, grades",
        ),
    ]
    .map(|(skin, name, path, about)| {
        format!("<a class=\"{skin}\" href=\"{path}\"><b>{name}</b><span>{about}</span></a>")
    })
    .concat();
    Html(format!(
        "<!doctype html><html lang=\"en\"><meta charset=\"utf-8\">\
         <meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\
         <title>Admin demos</title>\
         <link rel=\"stylesheet\" href=\"https://fonts.googleapis.com/css2?{FONTS}&display=swap\">\
         <style>{STYLE}</style>\
         <main><h1>Six admin panels</h1>{sign_in}<nav>{tiles}</nav></main></html>"
    ))
}

const FONTS: &str = "family=Bricolage+Grotesque:wght@800&family=Manrope:wght@500;800&\
                     family=Nunito:wght@600;900&family=Playfair+Display:wght@900&\
                     family=Barlow+Condensed:wght@600;800&family=Lora:wght@700";

const STYLE: &str = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/assets/home.css"));
