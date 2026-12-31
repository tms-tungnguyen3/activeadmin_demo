//! Sample rows for the rest of the shop and the other five panels. Each part
//! is skipped when its main table already has rows.

use chrono::{Datelike, Duration, NaiveDate, Utc};
use loco_rs::prelude::*;
use sea_orm::{
    ColumnTrait, DatabaseTransaction, EntityTrait, QueryFilter, QueryOrder, QuerySelect,
    TransactionTrait, Value,
};

use crate::{
    admin::{cms::slugify, kit, stock},
    models::{
        _entities::{
            attendances, employees, holidays, inventory_levels, orders, product_variants, products,
            purchase_order_items, purchase_orders, users as user_entity,
        },
        users,
    },
};

const FAMILY: &[&str] = &[
    "Nguyễn", "Trần", "Lê", "Phạm", "Hoàng", "Phan", "Vũ", "Đặng",
];
const GIVEN: &[&str] = &[
    "An", "Bình", "Chi", "Dũng", "Giang", "Hà", "Hải", "Khánh", "Linh", "Long", "Mai", "Minh",
    "Nam", "Ngọc", "Phúc", "Quân", "Thảo", "Trang", "Tuấn", "Vy",
];

/// A name that differs for neighbouring numbers, the same on every run.
fn person(i: i64) -> String {
    let i = i as usize;
    format!(
        "{} {}",
        FAMILY[(i * 3 + i / 7) % FAMILY.len()],
        GIVEN[(i * 7 + i / 3) % GIVEN.len()]
    )
}

fn today() -> NaiveDate {
    Utc::now().date_naive()
}

fn day(offset: i64) -> Value {
    (today() + Duration::days(offset)).into()
}

/// `offset` days from now.
fn at(offset: i64) -> Value {
    (Utc::now() + Duration::days(offset)).fixed_offset().into()
}

fn fail(message: String) -> Error {
    Error::string(&message)
}

/// Inserts a row, stamped `age` days ago.
async fn add(
    txn: &DatabaseTransaction,
    table: &str,
    age: i64,
    mut values: Vec<(&str, Value)>,
) -> Result<i64> {
    values.push(("created_at", at(-age)));
    values.push(("updated_at", at(-age)));
    kit::insert(txn, table, values).await.map_err(fail)
}

async fn empty(txn: &DatabaseTransaction, table: &str) -> Result<bool> {
    Ok(kit::count(txn, table, &[]).await.map_err(fail)? == 0)
}

pub async fn seed(ctx: &AppContext) -> Result<()> {
    let txn = ctx.db.begin().await?;
    if empty(&txn, "payments").await? {
        shop(&txn).await?;
    }
    if empty(&txn, "plans").await? {
        saas(&txn).await?;
    }
    if empty(&txn, "employees").await? {
        hr(&txn).await?;
    }
    if empty(&txn, "posts").await? {
        cms(&txn).await?;
    }
    if empty(&txn, "warehouses").await? {
        erp(&txn).await?;
    }
    if empty(&txn, "students").await? {
        education(&txn).await?;
    }
    match_stock(&txn).await?;
    mark_received(&txn).await?;
    older_attendance(&txn).await?;
    public_holidays(&txn).await?;
    txn.commit().await?;
    println!("Sample rows for the six panels are in place.");
    Ok(())
}

/// A staff and a viewer account, to show what each role may do.
pub async fn accounts(ctx: &AppContext, password: &str) -> Result<()> {
    for (who, role) in [("admin", "admin"), ("staff", "staff"), ("viewer", "viewer")] {
        let email = format!("{who}@example.com");
        if users::Model::find_by_email(&ctx.db, &email).await.is_ok() {
            continue;
        }
        users::Model::create_with_password(
            &ctx.db,
            &users::RegisterParams {
                email,
                password: password.to_string(),
                name: format!("Demo {role}"),
            },
        )
        .await?;
        let user = users::Model::find_by_email(&ctx.db, &format!("{who}@example.com")).await?;
        let mut user: user_entity::ActiveModel = user.into();
        user.role = sea_orm::Set(Some(role.to_string()));
        user_entity::Entity::update(user).exec(&ctx.db).await?;
    }
    Ok(())
}

async fn shop(txn: &DatabaseTransaction) -> Result<()> {
    for (code, kind, value, min, left) in [
        ("WELCOME10", "percent", 10, 0, 90),
        ("SALE50K", "fixed", 50_000, 500_000, 30),
        ("BIG15", "percent", 15, 3_000_000, 60),
        ("TET2026", "percent", 20, 0, -10),
    ] {
        add(
            txn,
            "coupons",
            20,
            vec![
                ("code", code.into()),
                ("kind", kind.into()),
                ("value", i64::from(value).into()),
                ("min_total", i64::from(min).into()),
                ("expires_on", day(left)),
                ("active", true.into()),
            ],
        )
        .await?;
    }
    let all = orders::Entity::find()
        .order_by_desc(orders::Column::OrderedAt)
        .limit(200)
        .all(txn)
        .await?;
    for (i, order) in all.iter().enumerate() {
        let age = (Utc::now() - order.ordered_at.with_timezone(&Utc)).num_days();
        let method = ["cod", "bank", "card", "momo"][i % 4];
        let paid = matches!(order.status.as_str(), "delivered" | "shipped") || i % 3 == 0;
        if order.status == "cancelled" {
            continue;
        }
        let mut payment = vec![
            ("order_id", order.id.into()),
            ("method", method.into()),
            ("amount", order.total.into()),
            ("status", if paid { "paid" } else { "pending" }.into()),
        ];
        if paid {
            payment.push(("paid_at", at(-age)));
        }
        add(txn, "payments", age, payment).await?;
        if matches!(order.status.as_str(), "shipped" | "delivered") {
            let delivered = order.status == "delivered";
            let mut shipment = vec![
                ("order_id", order.id.into()),
                (
                    "carrier",
                    ["Giao Hàng Nhanh", "Viettel Post", "J&T"][i % 3].into(),
                ),
                ("tracking", format!("VN{:08}", order.id * 7919).into()),
                (
                    "status",
                    if delivered { "delivered" } else { "in_transit" }.into(),
                ),
                ("shipped_at", at(-age)),
            ];
            if delivered {
                shipment.push(("delivered_at", at(-(age - 2).max(0))));
            }
            add(txn, "shipments", age, shipment).await?;
        }
        if order.status == "delivered" && i % 25 == 0 {
            add(
                txn,
                "refunds",
                age,
                vec![
                    ("order_id", order.id.into()),
                    ("amount", (order.total / 2).into()),
                    ("reason", "Damaged on arrival".into()),
                ],
            )
            .await?;
        }
    }
    let variants = product_variants::Entity::find().limit(80).all(txn).await?;
    for (i, variant) in variants.iter().enumerate() {
        add(
            txn,
            "stock_movements",
            60,
            vec![
                ("variant_id", variant.id.into()),
                ("change", (variant.stock + i as i64 % 9).into()),
                ("reason", "received".into()),
                ("reference", format!("GR-{:04}", i / 10 + 1).into()),
            ],
        )
        .await?;
    }
    let goods = products::Entity::find().limit(30).all(txn).await?;
    let comments = [
        "Đúng mô tả, giao nhanh.",
        "Chất lượng ổn so với giá.",
        "Màu hơi khác ảnh.",
        "Sẽ mua lại.",
        "Đóng gói cẩn thận.",
    ];
    for i in 0..90i64 {
        add(
            txn,
            "reviews",
            i % 40,
            vec![
                ("product_id", goods[i as usize % goods.len()].id.into()),
                ("customer_id", (1 + i % 90).into()),
                ("rating", (5 - (i * 7 % 9) / 3).into()),
                ("body", comments[i as usize % comments.len()].into()),
                (
                    "status",
                    if i % 6 == 0 { "pending" } else { "approved" }.into(),
                ),
            ],
        )
        .await?;
    }
    for product in products::Entity::find().all(txn).await? {
        // Six tenths of the lowest price of the product.
        let price = product_variants::Entity::find()
            .all(txn)
            .await?
            .iter()
            .filter(|v| v.product_id == product.id)
            .map(|v| v.price)
            .min();
        if let Some(price) = price {
            kit::update(
                txn,
                "products",
                product.id,
                vec![("cost", (price * 6 / 10).into())],
            )
            .await
            .map_err(fail)?;
        }
    }
    Ok(())
}

async fn saas(txn: &DatabaseTransaction) -> Result<()> {
    let plans: [(&str, i64, &str, i64); 4] = [
        ("Starter", 190_000, "monthly", 3),
        ("Team", 590_000, "monthly", 10),
        ("Business", 1_490_000, "monthly", 30),
        ("Enterprise", 29_000_000, "yearly", 200),
    ];
    let mut ids = Vec::new();
    for (name, price, interval, seats) in plans {
        let id = add(
            txn,
            "plans",
            300,
            vec![
                ("name", name.into()),
                ("price", price.into()),
                ("interval", interval.into()),
                ("seats", seats.into()),
                ("active", true.into()),
            ],
        )
        .await?;
        for (feature, limit) in [
            ("Projects", seats * 5),
            ("Storage (GB)", seats * 10),
            ("API calls (k)", seats * 100),
        ] {
            add(
                txn,
                "plan_features",
                300,
                vec![
                    ("plan_id", id.into()),
                    ("name", feature.into()),
                    ("limit_value", limit.into()),
                ],
            )
            .await?;
        }
        ids.push((id, price));
    }
    for i in 0..80i64 {
        let age = (i * 13) % 240;
        let account = add(
            txn,
            "accounts",
            age,
            vec![
                ("name", person(i).into()),
                ("email", format!("owner{i:03}@company.test").into()),
                (
                    "company",
                    format!("{} Co. {}", GIVEN[i as usize % GIVEN.len()], i + 1).into(),
                ),
                ("status", "active".into()),
            ],
        )
        .await?;
        add(
            txn,
            "payment_methods",
            age,
            vec![
                ("account_id", account.into()),
                ("kind", if i % 3 == 0 { "bank" } else { "card" }.into()),
                (
                    "label",
                    format!(
                        "{} ··{:04}",
                        if i % 3 == 0 { "VCB" } else { "Visa" },
                        1000 + i * 37 % 9000
                    )
                    .into(),
                ),
                ("primary_method", true.into()),
            ],
        )
        .await?;
        for month in 0..3 {
            add(
                txn,
                "usage_metrics",
                month * 30,
                vec![
                    ("account_id", account.into()),
                    ("metric", "api_calls".into()),
                    ("amount", (500 + i * 91 % 4000 + month * 120).into()),
                    ("measured_on", day(-month * 30)),
                ],
            )
            .await?;
        }
        let (plan, price) = ids[(i * 5 % 11) as usize % ids.len()];
        let status = match i % 10 {
            0 => "trialing",
            1 => "past_due",
            2 => "canceled",
            _ => "active",
        };
        let mut row = vec![
            ("account_id", account.into()),
            ("plan_id", plan.into()),
            ("status", status.into()),
            (
                "trial_ends_on",
                day(if status == "trialing" {
                    i % 14
                } else {
                    14 - age
                }),
            ),
            ("renews_on", day(i % 30)),
        ];
        if status == "canceled" {
            row.push(("canceled_on", day(-(i % 20))));
        }
        let subscription = add(txn, "subscriptions", age, row).await?;
        add(
            txn,
            "subscription_events",
            age,
            vec![
                ("subscription_id", subscription.into()),
                (
                    "event",
                    if status == "active" {
                        "converted"
                    } else {
                        "started"
                    }
                    .into(),
                ),
            ],
        )
        .await?;
        if status == "trialing" {
            continue;
        }
        let failed = status == "past_due";
        let mut invoice = vec![
            ("subscription_id", subscription.into()),
            ("number", format!("INV-{:06}", i + 1).into()),
            ("amount", price.into()),
            ("status", if failed { "failed" } else { "paid" }.into()),
            ("due_on", day(-(i % 25))),
        ];
        if !failed {
            invoice.push(("paid_at", at(-(i % 25))));
        }
        let invoice = add(txn, "saas_invoices", i % 30, invoice).await?;
        add(
            txn,
            "saas_payments",
            i % 25,
            vec![
                ("invoice_id", invoice.into()),
                ("amount", price.into()),
                ("status", if failed { "failed" } else { "succeeded" }.into()),
            ],
        )
        .await?;
    }
    Ok(())
}

async fn hr(txn: &DatabaseTransaction) -> Result<()> {
    let mut departments = Vec::new();
    let company = add(txn, "departments", 900, vec![("name", "Company".into())]).await?;
    for name in ["Engineering", "Sales", "Marketing", "Operations", "Finance"] {
        departments.push(
            add(
                txn,
                "departments",
                900,
                vec![("name", name.into()), ("parent_id", company.into())],
            )
            .await?,
        );
    }
    let mut positions = Vec::new();
    for (title, level) in [
        ("Developer", "junior"),
        ("Senior developer", "senior"),
        ("Account executive", "junior"),
        ("Designer", "senior"),
        ("Accountant", "senior"),
        ("Team lead", "lead"),
    ] {
        positions.push(
            add(
                txn,
                "positions",
                900,
                vec![("title", title.into()), ("level", level.into())],
            )
            .await?,
        );
    }
    let mut schedules = Vec::new();
    for (name, from, to) in [
        ("Office hours", "09:00", "18:00"),
        ("Early shift", "07:00", "16:00"),
    ] {
        schedules.push(
            add(
                txn,
                "work_schedules",
                900,
                vec![
                    ("name", name.into()),
                    ("starts_at", from.into()),
                    ("ends_at", to.into()),
                ],
            )
            .await?,
        );
    }
    for i in 0..60i64 {
        let n = i as usize;
        let hired = 40 + i * 23 % 1200;
        let salary = 12_000_000 + (i * 7 % 30) * 1_000_000;
        let employee = add(
            txn,
            "employees",
            hired,
            vec![
                ("name", person(i + 5).into()),
                ("email", format!("employee{i:03}@company.test").into()),
                ("department_id", departments[n % departments.len()].into()),
                (
                    "position_id",
                    positions[(n * 5 + 1) % positions.len()].into(),
                ),
                ("schedule_id", schedules[n % 2].into()),
                ("hired_on", day(-hired)),
                (
                    "status",
                    if i % 19 == 0 { "on_leave" } else { "active" }.into(),
                ),
                ("salary", salary.into()),
                ("leave_days", (12 - i % 7).into()),
            ],
        )
        .await?;
        add(
            txn,
            "contracts",
            hired,
            vec![
                ("employee_id", employee.into()),
                ("kind", ["permanent", "fixed", "probation"][n % 3].into()),
                ("status", "active".into()),
                ("starts_on", day(-hired)),
                (
                    "ends_on",
                    day(if i % 8 == 0 { 20 } else { 365 - hired % 300 }),
                ),
            ],
        )
        .await?;
        // The last ten working days.
        for back in 1..=70i64 {
            let date = today() - Duration::days(back);
            if date.weekday().number_from_monday() > 5 || (i + back) % 17 == 0 {
                continue;
            }
            let arrived = date
                .and_hms_opt(2, (i * 3 % 30) as u32, 0)
                .unwrap_or_default()
                .and_utc();
            let minutes = 480 + i % 60;
            add(
                txn,
                "attendances",
                back,
                vec![
                    ("employee_id", employee.into()),
                    ("day", date.into()),
                    ("check_in", arrived.fixed_offset().into()),
                    (
                        "check_out",
                        (arrived + Duration::minutes(minutes)).fixed_offset().into(),
                    ),
                    ("minutes", minutes.into()),
                ],
            )
            .await?;
        }
        if i % 3 == 0 {
            let from = i % 40 - 10;
            let days = 1 + i % 4;
            add(
                txn,
                "leave_requests",
                i % 20,
                vec![
                    ("employee_id", employee.into()),
                    ("starts_on", day(from)),
                    ("ends_on", day(from + days - 1)),
                    ("days", days.into()),
                    ("reason", ["Family", "Sick", "Holiday"][n % 3].into()),
                    (
                        "status",
                        ["pending", "approved", "approved", "rejected"][n % 4].into(),
                    ),
                ],
            )
            .await?;
        }
        let month = (today() - Duration::days(30)).format("%Y-%m").to_string();
        add(
            txn,
            "payrolls",
            20,
            vec![
                ("employee_id", employee.into()),
                ("month", month.into()),
                ("base", salary.into()),
                ("allowance", 1_000_000.into()),
                ("deduction", (salary / 20).into()),
                ("net", (salary + 1_000_000 - salary / 20).into()),
                ("status", "paid".into()),
            ],
        )
        .await?;
        if i % 2 == 0 {
            add(
                txn,
                "performance_reviews",
                60,
                vec![
                    ("employee_id", employee.into()),
                    ("period", "2026-H1".into()),
                    ("score", (3 + i % 3).into()),
                    ("comment", "Meets the goals of the period.".into()),
                ],
            )
            .await?;
        }
        add(
            txn,
            "employee_documents",
            hired,
            vec![
                ("employee_id", employee.into()),
                ("title", "Signed contract".into()),
            ],
        )
        .await?;
    }
    Ok(())
}

async fn cms(txn: &DatabaseTransaction) -> Result<()> {
    let mut authors = Vec::new();
    for i in 0..6i64 {
        authors.push(
            add(
                txn,
                "authors",
                400,
                vec![
                    ("name", person(i + 11).into()),
                    ("email", format!("author{i}@blog.test").into()),
                    ("bio", "Viết về sản phẩm và công nghệ.".into()),
                ],
            )
            .await?,
        );
    }
    let mut categories = Vec::new();
    for name in [
        "Công nghệ",
        "Đời sống",
        "Du lịch",
        "Kinh doanh",
        "Hướng dẫn",
    ] {
        categories.push(
            add(
                txn,
                "post_categories",
                400,
                vec![("name", name.into()), ("slug", slugify(name).into())],
            )
            .await?,
        );
    }
    let mut tags = Vec::new();
    for name in ["rust", "loco", "admin", "thiết kế", "mẹo hay", "đánh giá"] {
        tags.push(add(txn, "tags", 400, vec![("name", name.into())]).await?);
    }
    let subjects = [
        "Rust",
        "Đà Lạt",
        "làm việc từ xa",
        "quản lý kho",
        "thiết kế giao diện",
        "cà phê",
        "SQLite",
        "chăm sóc khách hàng",
    ];
    let openings = [
        "Bắt đầu với",
        "Mười điều về",
        "Kinh nghiệm",
        "Sai lầm thường gặp khi làm",
        "Ghi chép về",
    ];
    for i in 0..60i64 {
        let n = i as usize;
        let title = format!(
            "{} {}",
            openings[n % openings.len()],
            subjects[(n * 3 + n / 5) % subjects.len()]
        );
        let status = match i % 10 {
            0 | 1 => "draft",
            2 => "pending_review",
            3 => "scheduled",
            4 => "archived",
            _ => "published",
        };
        let age = i * 5 % 180;
        let mut post = vec![
            ("title", title.clone().into()),
            ("slug", format!("{}-{}", slugify(&title), i + 1).into()),
            ("author_id", authors[n % authors.len()].into()),
            ("category_id", categories[n * 3 % categories.len()].into()),
            (
                "body",
                format!("<p>{title}.</p><p>Nội dung mẫu cho bản demo.</p>").into(),
            ),
            ("status", status.into()),
        ];
        match status {
            "published" => {
                post.push(("publish_at", at(-age)));
                post.push(("published_at", at(-age)));
                post.push(("views", (100 + i * 397 % 5000).into()));
            }
            "scheduled" => post.push(("publish_at", at(1 + i % 20))),
            _ => {}
        }
        let id = add(txn, "posts", age, post).await?;
        for tag in [tags[n % tags.len()], tags[(n + 2) % tags.len()]] {
            add(
                txn,
                "post_tags",
                age,
                vec![("post_id", id.into()), ("tag_id", tag.into())],
            )
            .await?;
        }
        if status == "published" && i % 3 != 0 {
            add(
                txn,
                "post_comments",
                age,
                vec![
                    ("post_id", id.into()),
                    ("name", person(i + 30).into()),
                    ("body", "Bài viết hữu ích, cảm ơn bạn.".into()),
                    (
                        "status",
                        if i % 4 == 0 { "pending" } else { "approved" }.into(),
                    ),
                ],
            )
            .await?;
        }
    }
    for name in ["Giới thiệu", "Liên hệ", "Chính sách bảo mật", "Điều khoản"] {
        add(
            txn,
            "pages",
            200,
            vec![
                ("title", name.into()),
                ("slug", slugify(name).into()),
                ("body", format!("<p>{name}</p>").into()),
                ("status", "draft".into()),
            ],
        )
        .await?;
    }
    Ok(())
}

async fn erp(txn: &DatabaseTransaction) -> Result<()> {
    let variants = product_variants::Entity::find().limit(60).all(txn).await?;
    let mut warehouses = Vec::new();
    for (name, city) in [
        ("Kho Bắc", "Hà Nội"),
        ("Kho Trung", "Đà Nẵng"),
        ("Kho Nam", "TP. Hồ Chí Minh"),
    ] {
        warehouses.push(
            add(
                txn,
                "warehouses",
                500,
                vec![("name", name.into()), ("city", city.into())],
            )
            .await?,
        );
    }
    let mut suppliers = Vec::new();
    for (i, name) in [
        "An Phát",
        "Bình Minh",
        "Cường Thịnh",
        "Đại Việt",
        "Gia Hưng",
        "Hải Âu",
        "Kim Long",
        "Minh Quang",
    ]
    .iter()
    .enumerate()
    {
        suppliers.push(
            add(
                txn,
                "suppliers",
                500,
                vec![
                    ("name", format!("Công ty {name}").into()),
                    ("email", format!("sales{i}@supplier.test").into()),
                    ("phone", format!("0280000{i:03}").into()),
                ],
            )
            .await?,
        );
    }
    for (w, &warehouse) in warehouses.iter().enumerate() {
        for (i, variant) in variants.iter().enumerate() {
            let quantity = ((i * 11 + w * 17) % 90) as i64;
            add(
                txn,
                "inventory_levels",
                30,
                vec![
                    ("warehouse_id", warehouse.into()),
                    ("variant_id", variant.id.into()),
                    ("quantity", quantity.into()),
                    ("reorder_at", 10.into()),
                ],
            )
            .await?;
            if quantity > 0 {
                add(
                    txn,
                    "inventory_transactions",
                    30,
                    vec![
                        ("warehouse_id", warehouse.into()),
                        ("variant_id", variant.id.into()),
                        ("change", quantity.into()),
                        ("reason", "opening".into()),
                    ],
                )
                .await?;
            }
        }
    }
    for i in 0..40usize {
        let status = [
            "received",
            "received",
            "approved",
            "submitted",
            "draft",
            "canceled",
        ][i % 6];
        let lines: Vec<(i64, i64, i64)> = (0..1 + i % 3)
            .map(|k| {
                let v = &variants[(i * 7 + k * 13) % variants.len()];
                (v.id, 5 + ((i + k) % 20) as i64, v.price * 6 / 10)
            })
            .collect();
        let age = (i * 3) as i64;
        let order = add(
            txn,
            "purchase_orders",
            age,
            vec![
                ("code", format!("PO-{:05}", i + 1).into()),
                ("supplier_id", suppliers[i % suppliers.len()].into()),
                ("warehouse_id", warehouses[i % warehouses.len()].into()),
                ("status", status.into()),
                ("total", lines.iter().map(|l| l.1 * l.2).sum::<i64>().into()),
            ],
        )
        .await?;
        for (variant, quantity, cost) in lines {
            add(
                txn,
                "purchase_order_items",
                age,
                vec![
                    ("purchase_order_id", order.into()),
                    ("variant_id", variant.into()),
                    ("quantity", quantity.into()),
                    ("unit_cost", cost.into()),
                ],
            )
            .await?;
        }
    }
    for i in 0..16usize {
        let kind = ["receipt", "issue", "transfer", "adjustment"][i % 4];
        let mut document = vec![
            ("kind", kind.into()),
            (
                "code",
                format!("{}-{:05}", ["GR", "GI", "TR", "AD"][i % 4], i + 1).into(),
            ),
            ("warehouse_id", warehouses[i % 3].into()),
            ("variant_id", variants[i * 3 % variants.len()].id.into()),
            ("quantity", (1 + (i % 5) as i64).into()),
            ("status", "draft".into()),
        ];
        if kind == "transfer" {
            document.push(("target_warehouse_id", warehouses[(i + 1) % 3].into()));
        }
        add(txn, "stock_documents", i as i64, document).await?;
    }
    Ok(())
}

async fn education(txn: &DatabaseTransaction) -> Result<()> {
    let mut courses = Vec::new();
    for (code, name, fee) in [
        ("WEB", "Lập trình Web", 6_000_000),
        ("DATA", "Phân tích dữ liệu", 7_500_000),
        ("UI", "Thiết kế giao diện", 5_000_000),
        ("ENG", "Tiếng Anh giao tiếp", 3_500_000),
    ] {
        let id = add(
            txn,
            "courses",
            300,
            vec![
                ("code", code.into()),
                ("name", name.into()),
                ("fee", i64::from(fee).into()),
                ("active", true.into()),
            ],
        )
        .await?;
        for part in ["Cơ bản", "Thực hành", "Đồ án"] {
            add(
                txn,
                "subjects",
                300,
                vec![
                    ("name", format!("{name}: {part}").into()),
                    ("course_id", id.into()),
                ],
            )
            .await?;
        }
        courses.push((id, i64::from(fee)));
    }
    let semester = add(
        txn,
        "semesters",
        100,
        vec![
            ("name", "Đông 2026".into()),
            ("starts_on", day(-60)),
            ("ends_on", day(60)),
        ],
    )
    .await?;
    let mut teachers = Vec::new();
    for i in 0..8i64 {
        teachers.push(
            add(
                txn,
                "teachers",
                300,
                vec![
                    ("name", person(i + 21).into()),
                    ("email", format!("teacher{i}@school.test").into()),
                ],
            )
            .await?,
        );
    }
    let mut students = Vec::new();
    for i in 0..120i64 {
        students.push(
            add(
                txn,
                "students",
                i % 90,
                vec![
                    ("name", person(i + 2).into()),
                    ("email", format!("student{i:03}@school.test").into()),
                    ("born_on", day(-365 * 20 - i * 17)),
                ],
            )
            .await?,
        );
    }
    let mut classes = Vec::new();
    let monday = today() - Duration::days(i64::from(today().weekday().num_days_from_monday()));
    for i in 0..8usize {
        let (course, fee) = courses[i % courses.len()];
        let class = add(
            txn,
            "classes",
            80,
            vec![
                ("name", format!("K{:02}", i + 1).into()),
                ("course_id", course.into()),
                ("semester_id", semester.into()),
                ("teacher_id", teachers[i].into()),
                ("capacity", 30.into()),
            ],
        )
        .await?;
        // Two evenings a week, four classes a night in four rooms.
        for week in 0..4i64 {
            for extra in [0, 3] {
                let date = monday + Duration::days(week * 7 + (i / 4) as i64 + extra);
                let start = date.and_hms_opt(11, 0, 0).unwrap_or_default().and_utc();
                add(
                    txn,
                    "class_schedules",
                    60,
                    vec![
                        ("class_id", class.into()),
                        ("starts_at", start.fixed_offset().into()),
                        (
                            "ends_at",
                            (start + Duration::hours(2)).fixed_offset().into(),
                        ),
                        ("room", format!("P{}", 101 + i % 4).into()),
                    ],
                )
                .await?;
            }
        }
        add(
            txn,
            "exams",
            30,
            vec![
                ("class_id", class.into()),
                ("title", "Giữa kỳ".into()),
                ("held_on", day(10 + i as i64)),
            ],
        )
        .await?;
        classes.push((class, fee));
    }
    for (i, &student) in students.iter().enumerate() {
        let (class, fee) = classes[i % classes.len()];
        let status = match i % 12 {
            0 => "pending",
            1 => "approved",
            2 => "rejected",
            _ => "enrolled",
        };
        let enrollment = add(
            txn,
            "enrollments",
            (i % 60) as i64,
            vec![
                ("class_id", class.into()),
                ("student_id", student.into()),
                ("status", status.into()),
            ],
        )
        .await?;
        if status != "enrolled" {
            continue;
        }
        let n = i as i64;
        let (assignment, midterm, last) = (50 + n * 7 % 50, 40 + n * 11 % 60, 35 + n * 13 % 65);
        let total = (assignment * 20 + midterm * 30 + last * 50 + 50) / 100;
        add(
            txn,
            "grades",
            10,
            vec![
                ("enrollment_id", enrollment.into()),
                ("assignment", assignment.into()),
                ("midterm", midterm.into()),
                ("final_score", last.into()),
                ("total", total.into()),
                (
                    "status",
                    if i % 3 == 0 { "published" } else { "draft" }.into(),
                ),
            ],
        )
        .await?;
        let paid = i % 4 != 0;
        let mut bill = vec![
            ("enrollment_id", enrollment.into()),
            ("amount", fee.into()),
            ("due_on", day(30 - (n % 60))),
            ("status", if paid { "paid" } else { "unpaid" }.into()),
        ];
        if paid {
            bill.push(("paid_at", at(-(n % 30))));
        }
        add(txn, "tuition_payments", n % 30, bill).await?;
        for week in 1..=4i64 {
            add(
                txn,
                "attendance_records",
                week * 7,
                vec![
                    ("enrollment_id", enrollment.into()),
                    ("day", day(-week * 7)),
                    (
                        "status",
                        if (n + week) % 9 == 0 {
                            "absent"
                        } else {
                            "present"
                        }
                        .into(),
                    ),
                ],
            )
            .await?;
        }
    }
    Ok(())
}

/// Makes the warehouses and the variants tell the same story. A variant with
/// warehouse rows takes their total; one without gets its stock booked.
async fn match_stock(txn: &DatabaseTransaction) -> Result<()> {
    let held: std::collections::HashSet<i64> = inventory_levels::Entity::find()
        .all(txn)
        .await?
        .into_iter()
        .map(|l| l.variant_id)
        .collect();
    for variant in product_variants::Entity::find().all(txn).await? {
        if held.contains(&variant.id) {
            stock::refresh(txn, variant.id).await.map_err(fail)?;
        } else if variant.stock > 0 {
            stock::receive(txn, variant.id, variant.stock, "opening")
                .await
                .map_err(fail)?;
        }
    }
    Ok(())
}

/// Fills the weeks before the first recorded day, so a month's pay has days
/// to count.
async fn older_attendance(txn: &DatabaseTransaction) -> Result<()> {
    let Some(first) = attendances::Entity::find()
        .order_by_asc(attendances::Column::Day)
        .one(txn)
        .await?
    else {
        return Ok(());
    };
    let start = today() - Duration::days(70);
    for employee in employees::Entity::find().all(txn).await? {
        let days = start
            .iter_days()
            .take_while(|d| *d < first.day)
            .filter(|d| d.weekday().number_from_monday() <= 5);
        for date in days {
            let arrived = date.and_hms_opt(2, 0, 0).unwrap_or_default().and_utc();
            add(
                txn,
                "attendances",
                (today() - date).num_days(),
                vec![
                    ("employee_id", employee.id.into()),
                    ("day", date.into()),
                    ("check_in", arrived.fixed_offset().into()),
                    (
                        "check_out",
                        (arrived + Duration::hours(8)).fixed_offset().into(),
                    ),
                    ("minutes", 480.into()),
                ],
            )
            .await?;
        }
    }
    Ok(())
}

/// The lines of an order already received have arrived in full.
async fn mark_received(txn: &DatabaseTransaction) -> Result<()> {
    let received = purchase_orders::Entity::find()
        .filter(purchase_orders::Column::Status.eq("received"))
        .all(txn)
        .await?;
    for line in purchase_order_items::Entity::find().all(txn).await? {
        if line.received == 0 && received.iter().any(|o| o.id == line.purchase_order_id) {
            let all = vec![("received", line.quantity.into())];
            kit::update(txn, "purchase_order_items", line.id, all)
                .await
                .map_err(fail)?;
        }
    }
    Ok(())
}

/// The holidays that fall on the same date every year.
async fn public_holidays(txn: &DatabaseTransaction) -> Result<()> {
    if holidays::Entity::find().one(txn).await?.is_some() {
        return Ok(());
    }
    let year = today().year();
    for year in [year, year + 1] {
        for (month, date, name) in [
            (1, 1, "New Year's Day"),
            (4, 30, "Reunification Day"),
            (5, 1, "Labour Day"),
            (9, 2, "National Day"),
        ] {
            let Some(day) = chrono::NaiveDate::from_ymd_opt(year, month, date) else {
                continue;
            };
            kit::insert(
                txn,
                "holidays",
                vec![("day", day.into()), ("name", name.into())],
            )
            .await
            .map_err(fail)?;
        }
    }
    Ok(())
}
