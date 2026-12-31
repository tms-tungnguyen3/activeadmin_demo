//! Sample data for the demo panels: `cargo loco task seed_demo`.
//!
//! The same run gives the same data (dates count back from today). It adds
//! to what is there and does nothing when the shop already has orders.

use std::{io::Cursor, path::Path};

use chrono::{DateTime, Duration, FixedOffset, Utc};
use image::{ImageFormat, Rgb, RgbImage};
use loco_rs::prelude::*;
use sea_orm::{ActiveValue::Set, PaginatorTrait, TransactionTrait};

use crate::models::_entities::{
    categories, customers, order_items, orders, product_variants, products,
};

pub struct SeedDemo;

/// A small repeatable random number generator (xorshift).
struct Random(u64);

impl Random {
    fn below(&mut self, limit: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 % limit
    }

    fn pick<'a, T>(&mut self, items: &'a [T]) -> &'a T {
        &items[self.below(items.len() as u64) as usize]
    }
}

#[derive(Clone, Copy)]
enum Shape {
    Shirt,
    Device,
    Cup,
}

/// A child category, the shape of its pictures and its products.
type Category = (&'static str, Shape, &'static [&'static str]);

/// The catalog: a parent category with its children.
const CATALOG: &[(&str, &[Category])] = &[
    (
        "Clothing",
        &[
            (
                "T-Shirts",
                Shape::Shirt,
                &["Basic Tee", "Striped Tee", "Oversized Tee", "Pocket Tee"],
            ),
            (
                "Shirts",
                Shape::Shirt,
                &[
                    "Oxford Shirt",
                    "Linen Shirt",
                    "Denim Shirt",
                    "Flannel Shirt",
                ],
            ),
            (
                "Hoodies",
                Shape::Shirt,
                &["Zip Hoodie", "Pullover Hoodie", "Fleece Hoodie"],
            ),
            (
                "Jackets",
                Shape::Shirt,
                &["Rain Jacket", "Bomber Jacket", "Puffer Jacket"],
            ),
        ],
    ),
    (
        "Electronics",
        &[
            (
                "Phones",
                Shape::Device,
                &["Nova 5", "Nova 5 Pro", "Pixel Mini", "Orbit X"],
            ),
            (
                "Laptops",
                Shape::Device,
                &["Aero 13", "Aero 15", "Workbook 14"],
            ),
            (
                "Headphones",
                Shape::Device,
                &["Studio Over-Ear", "Sport Buds", "Quiet Buds"],
            ),
            (
                "Accessories",
                Shape::Device,
                &["USB-C Hub", "Fast Charger", "Power Bank", "Phone Stand"],
            ),
        ],
    ),
    (
        "Home",
        &[
            (
                "Kitchen",
                Shape::Cup,
                &["Ceramic Mug", "Glass Bottle", "Coffee Dripper", "Tea Pot"],
            ),
            (
                "Decor",
                Shape::Cup,
                &["Plant Pot", "Desk Vase", "Candle Jar", "Storage Jar"],
            ),
        ],
    ),
];

const FAMILY: &[&str] = &[
    "Nguyễn", "Trần", "Lê", "Phạm", "Hoàng", "Huỳnh", "Phan", "Vũ", "Đặng", "Bùi",
];
const GIVEN: &[&str] = &[
    "An", "Bình", "Chi", "Dũng", "Giang", "Hà", "Hải", "Hương", "Khánh", "Linh", "Long", "Mai",
    "Minh", "Nam", "Ngọc", "Phúc", "Quân", "Thảo", "Trang", "Tuấn",
];
const STREETS: &[&str] = &[
    "Lê Lợi",
    "Trần Hưng Đạo",
    "Nguyễn Huệ",
    "Hai Bà Trưng",
    "Lý Thường Kiệt",
];
const CITIES: &[&str] = &[
    "Hà Nội",
    "TP. Hồ Chí Minh",
    "Đà Nẵng",
    "Hải Phòng",
    "Cần Thơ",
];

/// A plain picture of the product: its shape on a pale background.
fn picture(shape: Shape, color: [u8; 3]) -> Result<Vec<u8>> {
    const SIZE: i32 = 480;
    let background = Rgb(color.map(|c| 255 - (255 - c) / 5));
    let image = RgbImage::from_fn(SIZE as u32, SIZE as u32, |x, y| {
        let (x, y) = (x as i32 - SIZE / 2, y as i32 - SIZE / 2);
        let inside = match shape {
            // Sleeves above, body below, a round neck cut out.
            Shape::Shirt => {
                let sleeves = (-130..-40).contains(&y) && x.abs() < 170;
                let body = (-40..150).contains(&y) && x.abs() < 100;
                let neck = x * x + (y + 135) * (y + 135) < 45 * 45;
                (sleeves || body) && !neck
            }
            // A screen with a border.
            Shape::Device => {
                let frame = x.abs() < 100 && y.abs() < 160;
                let screen = x.abs() < 86 && y.abs() < 132;
                frame && !screen
            }
            // A cup with a handle.
            Shape::Cup => {
                let body = x > -110 && x < 70 && y.abs() < 110;
                let ring = (x - 70) * (x - 70) + y * y;
                body || (x >= 70 && (40 * 40..75 * 75).contains(&ring))
            }
        };
        if inside {
            Rgb(color)
        } else {
            background
        }
    });
    let mut bytes = Cursor::new(Vec::new());
    image
        .write_to(&mut bytes, ImageFormat::Png)
        .map_err(|e| Error::string(&e.to_string()))?;
    Ok(bytes.into_inner())
}

/// Sizes, colors and the price range (in thousands of dong) of a shape.
fn variants_of(shape: Shape) -> (&'static [&'static str], &'static [&'static str], u64, u64) {
    match shape {
        Shape::Shirt => (&["S", "M", "L"], &["Black", "White"], 150, 900),
        Shape::Device => (&[""], &["Black", "Silver"], 250, 9_000),
        Shape::Cup => (&[""], &["White", "Green"], 80, 450),
    }
}

struct Variant {
    id: i64,
    price: i64,
}

#[async_trait]
impl Task for SeedDemo {
    fn task(&self) -> TaskInfo {
        TaskInfo {
            name: "seed_demo".to_string(),
            detail: "Sample records for the six demo panels".to_string(),
        }
    }

    async fn run(&self, ctx: &AppContext, vars: &task::Vars) -> Result<()> {
        shop(ctx).await?;
        super::seed_more::seed(ctx).await?;
        // `password:...` also makes the admin, staff and viewer accounts.
        if let Ok(password) = vars.cli_arg("password") {
            super::seed_more::accounts(ctx, password).await?;
        }
        Ok(())
    }
}

async fn shop(ctx: &AppContext) -> Result<()> {
    if orders::Entity::find().count(&ctx.db).await? > 0 {
        println!("The shop already has orders: nothing added.");
        return Ok(());
    }
    let mut random = Random(0x5EED_CAFE_2026);
    let now: DateTime<FixedOffset> = Utc::now().into();
    // One transaction, so a failure leaves nothing half done.
    let txn = ctx.db.begin().await?;
    let mut variants = Vec::new();
    let mut number = 0;

    for (parent, children) in CATALOG {
        let parent = categories::ActiveModel {
            name: Set((*parent).to_string()),
            ..Default::default()
        }
        .insert(&txn)
        .await?;
        for (name, shape, items) in *children {
            let category = categories::ActiveModel {
                name: Set((*name).to_string()),
                parent_id: Set(Some(parent.id)),
                ..Default::default()
            }
            .insert(&txn)
            .await?;
            for item in *items {
                number += 1;
                let color = [
                    40 + random.below(150) as u8,
                    40 + random.below(150) as u8,
                    60 + random.below(150) as u8,
                ];
                let path = format!("station/products/image/seed-{number}/product.png");
                ctx.storage
                    .upload(Path::new(&path), &picture(*shape, color)?.into())
                    .await
                    .map_err(|e| Error::string(&e.to_string()))?;
                let (sizes, colors, low, high) = variants_of(*shape);
                let price = (low + random.below(high - low)) as i64 * 1_000;
                let product = products::ActiveModel {
                    name: Set((*item).to_string()),
                    description: Set(Some(format!("{item}, from our {name} range."))),
                    category_id: Set(category.id),
                    active: Set(random.below(10) > 0),
                    published_on: Set(Some(
                        (now - Duration::days(random.below(300) as i64)).date_naive(),
                    )),
                    price: Set(Some(price.into())),
                    image: Set(Some(path)),
                    ..Default::default()
                }
                .insert(&txn)
                .await?;
                for size in sizes {
                    for color in colors {
                        let size = (!size.is_empty()).then(|| (*size).to_string());
                        let sku = format!(
                            "P{number:03}-{}{}",
                            color[..3].to_uppercase(),
                            size.as_deref().map(|s| format!("-{s}")).unwrap_or_default()
                        );
                        variants.push(
                            variant(&txn, &mut random, product.id, sku, size, color, price).await?,
                        );
                    }
                }
            }
        }
    }

    // Products that were there before get variants, and nothing else changes.
    let mut older = products::Entity::find().all(&txn).await?;
    older.sort_by_key(|p| p.id);
    for product in older {
        let has = product_variants::Entity::find()
            .filter(product_variants::Column::ProductId.eq(product.id))
            .count(&txn)
            .await?;
        if has > 0 {
            continue;
        }
        let price = (80 + random.below(920)) as i64 * 1_000;
        for color in ["Black", "White"] {
            let sku = format!("OLD{:03}-{}", product.id, color[..3].to_uppercase());
            variants.push(variant(&txn, &mut random, product.id, sku, None, color, price).await?);
        }
    }

    let mut buyers = Vec::new();
    for i in 1..=100 {
        let name = format!("{} {}", random.pick(FAMILY), random.pick(GIVEN));
        let joined = now - Duration::days(90 + random.below(200) as i64);
        let customer = customers::ActiveModel {
            name: Set(name),
            email: Set(format!("customer{i:03}@example.com")),
            phone: Set(Some(format!("09{:08}", random.below(100_000_000)))),
            address: Set(Some(format!(
                "{} {}, {}",
                1 + random.below(200),
                random.pick(STREETS),
                random.pick(CITIES)
            ))),
            created_at: Set(joined),
            updated_at: Set(joined),
            ..Default::default()
        }
        .insert(&txn)
        .await?;
        buyers.push(customer.id);
    }

    // Oldest first, so codes and IDs run with the dates.
    let mut ages: Vec<i64> = (0..500)
        .map(|_| random.below(90 * 24 * 60) as i64)
        .collect();
    ages.sort_unstable_by(|a, b| b.cmp(a));
    for (i, age) in ages.into_iter().enumerate() {
        let at = now - Duration::minutes(age);
        let days = age / (24 * 60);
        let roll = random.below(100);
        let status = if roll < 8 {
            "cancelled"
        } else if days > 10 {
            "delivered"
        } else if days > 5 {
            *random.pick(&["shipped", "delivered", "processing"])
        } else {
            *random.pick(&["pending", "pending", "confirmed", "processing", "shipped"])
        };
        let lines: Vec<(i64, i64, i64)> = (0..1 + random.below(3))
            .map(|_| {
                let variant = random.pick(&variants);
                (variant.id, variant.price, 1 + random.below(3) as i64)
            })
            .collect();
        let subtotal: i64 = lines.iter().map(|(_, price, n)| price * n).sum();
        let discount = (*random.pick(&[0, 0, 0, 20_000, 50_000, 100_000])).min(subtotal);
        let tax = (subtotal - discount) * 10 / 100;
        let order = orders::ActiveModel {
            code: Set(format!("ORD-{:06}", i + 1)),
            customer_id: Set(*random.pick(&buyers)),
            status: Set(status.to_string()),
            ordered_at: Set(at),
            discount: Set(discount),
            subtotal: Set(subtotal),
            tax: Set(tax),
            total: Set(subtotal - discount + tax),
            created_at: Set(at),
            updated_at: Set(at),
            ..Default::default()
        }
        .insert(&txn)
        .await?;
        for (variant_id, unit_price, quantity) in lines {
            order_items::ActiveModel {
                order_id: Set(order.id),
                variant_id: Set(variant_id),
                quantity: Set(quantity),
                unit_price: Set(unit_price),
                line_total: Set(unit_price * quantity),
                created_at: Set(at),
                updated_at: Set(at),
                ..Default::default()
            }
            .insert(&txn)
            .await?;
        }
    }
    txn.commit().await?;
    println!(
        "Added {number} products with pictures, {} variants, {} customers and 500 orders.",
        variants.len(),
        buyers.len()
    );
    Ok(())
}

async fn variant(
    txn: &sea_orm::DatabaseTransaction,
    random: &mut Random,
    product: i64,
    sku: String,
    size: Option<String>,
    color: &str,
    price: i64,
) -> Result<Variant> {
    // About one in ten is running out.
    let stock = if random.below(10) == 0 {
        random.below(5)
    } else {
        10 + random.below(70)
    };
    let row = product_variants::ActiveModel {
        product_id: Set(product),
        sku: Set(sku),
        size: Set(size),
        color: Set(Some(color.to_string())),
        price: Set(price),
        stock: Set(stock as i64),
        ..Default::default()
    }
    .insert(txn)
    .await?;
    Ok(Variant { id: row.id, price })
}
