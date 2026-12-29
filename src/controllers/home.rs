//! The page at `/`: what the demo is and how to sign in.

use loco_rs::prelude::*;

use crate::admin::{ADMIN_EMAIL, VIEWER_EMAIL};

async fn index() -> Result<Response> {
    let password = std::env::var("DEMO_PASSWORD").unwrap_or_else(|_| "demo1234".into());
    let page = include_str!("home.html")
        .replace("{admin}", ADMIN_EMAIL)
        .replace("{viewer}", VIEWER_EMAIL)
        .replace("{password}", &password.replace('&', "&amp;").replace('<', "&lt;"));
    format::html(&page)
}

pub fn routes() -> Routes {
    Routes::new().add("/", get(index))
}
