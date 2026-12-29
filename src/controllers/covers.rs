//! Product photos for the grid view, whose covers are plain web addresses.
//! Only that one folder is public.

use std::path::Path as StoragePath;

use axum::{extract::Path, http::header};
use loco_rs::prelude::*;

const FOLDER: &str = "station/products/image/";

/// The public address of the product photo stored at `path`.
pub fn url(path: &str) -> Option<String> {
    let file = path.strip_prefix(FOLDER)?;
    let base = std::env::var("PUBLIC_URL")
        .or_else(|_| std::env::var("RENDER_EXTERNAL_URL"))
        .unwrap_or_else(|_| {
            let port = std::env::var("PORT").unwrap_or_else(|_| "5150".into());
            format!("http://localhost:{port}")
        });
    Some(format!("{}/covers/{file}", base.trim_end_matches('/')))
}

async fn show(State(ctx): State<AppContext>, Path((id, name)): Path<(String, String)>) -> Result<Response> {
    let plain = |part: &str| !part.starts_with('.') && !part.contains(['/', '\\']);
    if !plain(&id) || !plain(&name) {
        return not_found();
    }
    let path = format!("{FOLDER}{id}/{name}");
    let Ok(bytes) = ctx.storage.download::<Vec<u8>>(StoragePath::new(&path)).await else {
        return not_found();
    };
    let kind = match name.rsplit_once('.').map(|(_, extension)| extension) {
        Some("png") => "image/png",
        Some("jpg" | "jpeg") => "image/jpeg",
        Some("webp") => "image/webp",
        Some("gif") => "image/gif",
        _ => return not_found(),
    };
    Ok((
        [(header::CONTENT_TYPE, kind), (header::X_CONTENT_TYPE_OPTIONS, "nosniff")],
        bytes,
    )
        .into_response())
}

pub fn routes() -> Routes {
    Routes::new().add("/covers/{id}/{name}", get(show))
}
