//! The page at `/`: one tile for each panel.

use axum::response::Html;

pub async fn page() -> Html<String> {
    let tiles: String = [
        (
            "E-commerce",
            "/admin-ecommerce",
            "Catalog, orders, payments",
        ),
        ("SaaS", "/admin-saas", "Plans, subscriptions, billing"),
        ("HR", "/admin-hr", "Employees, attendance, leave"),
        ("CMS", "/admin-cms", "Posts, media, publishing"),
        ("ERP", "/admin-erp", "Warehouses, purchasing, stock"),
        (
            "Education",
            "/admin-education",
            "Classes, enrollments, grades",
        ),
    ]
    .map(|(name, path, about)| format!("<a href=\"{path}\"><b>{name}</b><span>{about}</span></a>"))
    .concat();
    Html(format!(
        "<!doctype html><html lang=\"en\"><meta charset=\"utf-8\">\
         <meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\
         <title>Admin demos</title><style>\
         :root{{color-scheme:light dark}}\
         body{{font:16px system-ui,sans-serif;max-width:46rem;margin:3rem auto;padding:0 1rem}}\
         main{{display:grid;gap:1rem;grid-template-columns:repeat(auto-fit,minmax(13rem,1fr))}}\
         a{{display:grid;gap:.4rem;padding:1.2rem;border:1px solid #8886;border-radius:.6rem;\
         color:inherit;text-decoration:none}}a:hover{{border-color:currentColor}}\
         span{{opacity:.6;font-size:.85rem}}</style>\
         <h1>Admin demos</h1><main>{tiles}</main></html>"
    ))
}
