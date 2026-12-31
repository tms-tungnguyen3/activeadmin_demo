//! The rest of the shop, and the tables of the other five industries.

use sea_orm_migration::prelude::*;

use crate::spec::{add, create};

#[derive(DeriveMigrationName)]
pub struct Migration;

const ADDED: &[(&str, &str)] = &[
    ("products", "cost:i?"),
    ("products", "photos:j?"),
    ("products", "deleted_at:at?"),
    ("orders", "coupon_id:i?"),
];

/// In the order they can be created: a table after the ones it points at.
const TABLES: &[(&str, &[&str])] = &[
    (
        "admin_versions",
        &["resource:s", "record_id:s", "user_pid:s", "snapshot:j"],
    ),
    // Shop
    (
        "coupons",
        &[
            "code:s!",
            "kind:s=percent",
            "value:i",
            "min_total:i",
            "expires_on:d?",
            "active:f",
        ],
    ),
    (
        "payments",
        &[
            "order_id:>orders",
            "method:s",
            "status:s=pending",
            "amount:i",
            "paid_at:at?",
            "reference:s?",
        ],
    ),
    (
        "shipments",
        &[
            "order_id:>orders",
            "carrier:s",
            "tracking:s?",
            "status:s=preparing",
            "shipped_at:at?",
            "delivered_at:at?",
        ],
    ),
    (
        "refunds",
        &[
            "order_id:>orders",
            "amount:i",
            "reason:s?",
            "status:s=requested",
        ],
    ),
    (
        "stock_movements",
        &[
            "variant_id:>product_variants",
            "change:i",
            "reason:s",
            "reference:s?",
        ],
    ),
    (
        "reviews",
        &[
            "product_id:>products",
            "customer_id:>customers",
            "rating:i",
            "body:t?",
            "status:s=pending",
        ],
    ),
    // SaaS
    (
        "accounts",
        &["name:s", "email:s!", "company:s?", "status:s=active"],
    ),
    (
        "plans",
        &[
            "name:s!",
            "price:i",
            "interval:s=monthly",
            "seats:i",
            "active:f",
        ],
    ),
    (
        "plan_features",
        &["plan_id:>plans", "name:s", "limit_value:i?"],
    ),
    (
        "subscriptions",
        &[
            "account_id:>accounts",
            "plan_id:>plans",
            "status:s=trialing",
            "trial_ends_on:d?",
            "renews_on:d?",
            "canceled_on:d?",
        ],
    ),
    (
        "saas_invoices",
        &[
            "subscription_id:>subscriptions",
            "number:s!",
            "amount:i",
            "status:s=open",
            "due_on:d",
            "paid_at:at?",
        ],
    ),
    (
        "saas_payments",
        &[
            "invoice_id:>saas_invoices",
            "amount:i",
            "status:s=succeeded",
            "reference:s?",
        ],
    ),
    (
        "payment_methods",
        &[
            "account_id:>accounts",
            "kind:s",
            "label:s",
            "primary_method:f",
        ],
    ),
    (
        "usage_metrics",
        &[
            "account_id:>accounts",
            "metric:s",
            "amount:i",
            "measured_on:d",
        ],
    ),
    (
        "subscription_events",
        &["subscription_id:>subscriptions", "event:s", "detail:s?"],
    ),
    // HR
    ("departments", &["name:s", "parent_id:i?"]),
    ("positions", &["title:s", "level:s=junior"]),
    ("work_schedules", &["name:s", "starts_at:s", "ends_at:s"]),
    (
        "employees",
        &[
            "name:s",
            "email:s!",
            "department_id:>departments",
            "position_id:>positions",
            "schedule_id:>work_schedules",
            "hired_on:d",
            "status:s=active",
            "salary:i",
            "leave_days:i",
            "photo:s?",
        ],
    ),
    (
        "contracts",
        &[
            "employee_id:>employees",
            "kind:s",
            "status:s=draft",
            "starts_on:d",
            "ends_on:d?",
        ],
    ),
    (
        "attendances",
        &[
            "employee_id:>employees",
            "day:d",
            "check_in:at",
            "check_out:at?",
            "minutes:i",
        ],
    ),
    (
        "leave_requests",
        &[
            "employee_id:>employees",
            "starts_on:d",
            "ends_on:d",
            "days:i",
            "reason:s?",
            "status:s=pending",
        ],
    ),
    (
        "payrolls",
        &[
            "employee_id:>employees",
            "month:s",
            "base:i",
            "allowance:i",
            "deduction:i",
            "net:i",
            "status:s=draft",
        ],
    ),
    (
        "performance_reviews",
        &[
            "employee_id:>employees",
            "period:s",
            "score:i",
            "comment:t?",
        ],
    ),
    (
        "employee_documents",
        &["employee_id:>employees", "title:s", "file:s?"],
    ),
    // CMS
    ("authors", &["name:s", "email:s!", "bio:t?"]),
    ("post_categories", &["name:s", "slug:s!"]),
    ("tags", &["name:s!"]),
    (
        "posts",
        &[
            "title:s",
            "slug:s!",
            "author_id:>authors",
            "category_id:>post_categories",
            "body:t?",
            "status:s=draft",
            "publish_at:at?",
            "published_at:at?",
            "views:i",
            "cover:s?",
            "seo_title:s?",
            "seo_description:s?",
        ],
    ),
    ("post_tags", &["post_id:>posts", "tag_id:>tags"]),
    (
        "pages",
        &["title:s", "slug:s!", "body:t?", "status:s=draft"],
    ),
    (
        "post_comments",
        &["post_id:>posts", "name:s", "body:t", "status:s=pending"],
    ),
    ("assets", &["title:s", "file:s?"]),
    // ERP
    ("warehouses", &["name:s!", "city:s"]),
    ("suppliers", &["name:s!", "email:s?", "phone:s?"]),
    (
        "inventory_levels",
        &[
            "warehouse_id:>warehouses",
            "variant_id:>product_variants",
            "quantity:i",
            "reorder_at:i",
        ],
    ),
    (
        "purchase_orders",
        &[
            "code:s!",
            "supplier_id:>suppliers",
            "warehouse_id:>warehouses",
            "status:s=draft",
            "total:i",
            "note:t?",
        ],
    ),
    (
        "purchase_order_items",
        &[
            "purchase_order_id:>purchase_orders",
            "variant_id:>product_variants",
            "quantity:i",
            "unit_cost:i",
        ],
    ),
    (
        "stock_documents",
        &[
            "kind:s",
            "code:s!",
            "warehouse_id:>warehouses",
            "target_warehouse_id:i?",
            "variant_id:>product_variants",
            "quantity:i",
            "status:s=draft",
            "note:s?",
        ],
    ),
    (
        "inventory_transactions",
        &[
            "warehouse_id:>warehouses",
            "variant_id:>product_variants",
            "change:i",
            "reason:s",
            "reference:s?",
        ],
    ),
    // Education
    ("courses", &["code:s!", "name:s", "fee:i", "active:f"]),
    ("subjects", &["name:s!", "course_id:>courses"]),
    ("semesters", &["name:s!", "starts_on:d", "ends_on:d"]),
    ("teachers", &["name:s", "email:s!", "phone:s?"]),
    (
        "students",
        &["name:s", "email:s!", "born_on:d?", "phone:s?"],
    ),
    (
        "classes",
        &[
            "name:s!",
            "course_id:>courses",
            "semester_id:>semesters",
            "teacher_id:>teachers",
            "capacity:i",
        ],
    ),
    (
        "class_schedules",
        &["class_id:>classes", "starts_at:at", "ends_at:at", "room:s"],
    ),
    (
        "enrollments",
        &[
            "class_id:>classes",
            "student_id:>students",
            "status:s=pending",
        ],
    ),
    (
        "attendance_records",
        &["enrollment_id:>enrollments", "day:d", "status:s=present"],
    ),
    ("exams", &["class_id:>classes", "title:s", "held_on:d"]),
    (
        "grades",
        &[
            "enrollment_id:>enrollments",
            "assignment:i",
            "midterm:i",
            "final_score:i",
            "total:i",
            "status:s=draft",
        ],
    ),
    (
        "tuition_payments",
        &[
            "enrollment_id:>enrollments",
            "amount:i",
            "due_on:d",
            "status:s=unpaid",
            "paid_at:at?",
        ],
    ),
    (
        "certificates",
        &["enrollment_id:>enrollments", "number:s!", "issued_on:d"],
    ),
];

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, m: &SchemaManager) -> Result<(), DbErr> {
        for (table, spec) in ADDED {
            add(m, table, spec).await?;
        }
        for (table, columns) in TABLES {
            create(m, table, columns).await?;
        }
        Ok(())
    }

    async fn down(&self, m: &SchemaManager) -> Result<(), DbErr> {
        for (table, _) in TABLES.iter().rev() {
            m.drop_table(Table::drop().table(Alias::new(*table)).take())
                .await?;
        }
        for (table, spec) in ADDED {
            let column = spec.split(':').next().unwrap_or_default();
            m.alter_table(
                Table::alter()
                    .table(Alias::new(*table))
                    .drop_column(Alias::new(column))
                    .take(),
            )
            .await?;
        }
        Ok(())
    }
}
