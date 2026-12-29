//! The demo's data: rows from `seed.sql`, pictures drawn here, and two accounts.

use std::{io::Cursor, path::Path};

use image::{ImageFormat, Rgb, RgbImage};
use loco_rs::prelude::*;
use sea_orm::ConnectionTrait;

use crate::admin::{ADMIN_EMAIL, VIEWER_EMAIL};
use crate::models::users::{self, RegisterParams};

/// The password of both accounts, from `DEMO_PASSWORD`.
fn password() -> String {
    std::env::var("DEMO_PASSWORD").unwrap_or_else(|_| "demo1234".into())
}

/// Seed an empty database, or any database when the demo resets itself: a free
/// host sleeps before a timer would fire. Pictures are drawn again on every
/// start, as such a host keeps no files.
pub async fn on_boot(ctx: &AppContext) -> Result<()> {
    accounts(ctx).await?;
    let count = crate::models::_entities::products::Entity::find()
        .count(&ctx.db)
        .await?;
    if count == 0 || reset_hours().is_some() {
        rows(ctx).await?;
    }
    pictures(ctx).await
}

/// How often to put the data back, from `DEMO_RESET_HOURS`. Unset or 0: never.
pub fn reset_hours() -> Option<u64> {
    let hours = std::env::var("DEMO_RESET_HOURS").ok()?;
    hours.parse().ok().filter(|hours| *hours > 0)
}

/// Throw away what visitors changed.
pub async fn reset(ctx: &AppContext) -> Result<()> {
    rows(ctx).await?;
    pictures(ctx).await
}

async fn rows(ctx: &AppContext) -> Result<()> {
    ctx.db.execute_unprepared(include_str!("seed.sql")).await?;
    Ok(())
}

async fn accounts(ctx: &AppContext) -> Result<()> {
    for (email, name) in [(ADMIN_EMAIL, "Alex Admin"), (VIEWER_EMAIL, "Vic Viewer")] {
        if users::Model::find_by_email(&ctx.db, email).await.is_err() {
            let params = RegisterParams {
                email: email.into(),
                password: password(),
                name: name.into(),
            };
            users::Model::create_with_password(&ctx.db, &params).await?;
        }
    }
    Ok(())
}

async fn pictures(ctx: &AppContext) -> Result<()> {
    const COLORS: [u32; 20] = [
        0x6366f1, 0xf59e0b, 0xef4444, 0x10b981, 0x0ea5e9, 0x78716c, 0xa16207, 0x14b8a6, 0xb45309,
        0x334155, 0x8b5cf6, 0x64748b, 0x111827, 0xdb2777, 0x2563eb, 0x059669, 0x92400e, 0x0891b2,
        0x7c3aed, 0xe11d48,
    ];
    let mut files = Vec::new();
    for (i, color) in COLORS.iter().enumerate() {
        let n = i + 1;
        files.push((format!("station/products/image/seed-{n}/photo.png"), product(*color, i)?));
        if n <= 12 {
            files.push((format!("station/customers/avatar/seed-{n}/photo.png"), avatar(*color)?));
        }
        if n <= 6 {
            files.push((format!("station/assets/file/seed-{n}/photo.png"), product(*color, i + 3)?));
        }
    }
    for (path, bytes) in files {
        ctx.storage.upload(Path::new(&path), &bytes.into()).await?;
    }
    Ok(())
}

fn rgb(color: u32) -> [f32; 3] {
    [(color >> 16) as u8, (color >> 8) as u8, color as u8].map(f32::from)
}

fn mix(from: [f32; 3], to: [f32; 3], t: f32) -> [f32; 3] {
    std::array::from_fn(|i| from[i] + (to[i] - from[i]) * t)
}

fn png(size: u32, pixel: impl Fn(f32, f32) -> [f32; 3]) -> Result<Vec<u8>> {
    let image = RgbImage::from_fn(size, size, |x, y| {
        let at = |v: u32| v as f32 / size as f32;
        Rgb(pixel(at(x), at(y)).map(|c| c as u8))
    });
    let mut out = Cursor::new(Vec::new());
    image.write_to(&mut out, ImageFormat::Png).map_err(Error::msg)?;
    Ok(out.into_inner())
}

/// How much of a pixel a shape covers, with a soft one-pixel edge.
fn cover(distance: f32) -> f32 {
    (0.5 - distance * 400.0).clamp(0.0, 1.0)
}

fn rounded_box(x: f32, y: f32, center: (f32, f32), half: (f32, f32), radius: f32) -> f32 {
    let dx = (x - center.0).abs() - half.0 + radius;
    let dy = (y - center.1).abs() - half.1 + radius;
    dx.max(0.0).hypot(dy.max(0.0)) + dx.max(dy).min(0.0) - radius
}

/// A still life: a shape in the product's colour on a tinted backdrop.
fn product(color: u32, kind: usize) -> Result<Vec<u8>> {
    let tint = rgb(color);
    let white = [255.0; 3];
    png(400, move |x, y| {
        let mut out = mix(mix(tint, white, 0.93), mix(tint, white, 0.72), (x + y) / 2.0);
        let shadow = ((x - 0.5) / 0.30).hypot((y - 0.80) / 0.045);
        out = mix(out, [30.0, 30.0, 50.0], (1.0 - shadow).clamp(0.0, 1.0) * 0.28);
        let shape = match kind % 4 {
            0 => (x - 0.5).hypot(y - 0.52) - 0.25,
            1 => rounded_box(x, y, (0.5, 0.52), (0.19, 0.27), 0.08),
            2 => rounded_box(x, y, (0.5, 0.58), (0.28, 0.18), 0.05),
            _ => rounded_box(x, y, (0.5, 0.52), (0.22, 0.25), 0.22),
        };
        let lit = mix(mix(tint, white, 0.35), tint, ((x + y) - 0.55).clamp(0.0, 1.0));
        out = mix(out, lit, cover(shape));
        let shine = (x - 0.42).hypot(y - 0.42) - 0.035;
        mix(out, white, cover(shine) * 0.75)
    })
}

fn avatar(color: u32) -> Result<Vec<u8>> {
    let tint = rgb(color);
    let white = [255.0; 3];
    png(160, move |x, y| {
        let out = mix(mix(tint, white, 0.25), tint, y);
        let head = (x - 0.5).hypot(y - 0.40) - 0.17;
        let body = rounded_box(x, y, (0.5, 0.98), (0.30, 0.32), 0.26);
        mix(out, mix(tint, white, 0.88), cover(head).max(cover(body)))
    })
}
