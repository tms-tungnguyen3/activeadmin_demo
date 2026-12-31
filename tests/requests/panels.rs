use activeadmin::{
    testing::{ActionRequest, Client},
    ActiveAdmin,
};
use activeadmin_demo::{
    admin::{cms, education, erp, hr, saas},
    app::App,
    models::users,
    tasks::seed_demo::SeedDemo,
};
use loco_rs::{app::AppContext, task::Task, testing::prelude::*};
use sea_orm::{ActiveModelTrait, IntoActiveModel, Set};
use serde_json::{json, Map, Value};
use serial_test::serial;

async fn admin(ctx: &AppContext) -> &'static str {
    let user = users::Model::create_with_password(
        &ctx.db,
        &users::RegisterParams {
            email: "boss@example.com".into(),
            password: "12341234".into(),
            name: "Boss".into(),
        },
    )
    .await
    .unwrap();
    let pid: &'static str = user.pid.to_string().leak();
    let mut user = user.into_active_model();
    user.role = Set(Some("admin".into()));
    user.update(&ctx.db).await.unwrap();
    pid
}

async fn seeded(ctx: &AppContext) -> &'static str {
    SeedDemo.run(ctx, &Default::default()).await.unwrap();
    admin(ctx).await
}

fn mount<'a>(panel: ActiveAdmin, ctx: &'a AppContext, pid: &'a str) -> Client<'a> {
    Client::mount(panel, ctx).unwrap().as_user(pid)
}

async fn first(client: &Client<'_>, resource: &str, scope: &[(&str, &str)]) -> Value {
    let (status, page) = client.list(resource, scope).await.unwrap();
    assert!(status.is_success(), "{resource}: {page}");
    let rows = page["items"].as_array().or_else(|| page["rows"].as_array());
    rows.and_then(|rows| rows.first())
        .unwrap_or_else(|| panic!("no {resource}: {page}"))
        .clone()
}

async fn create(client: &Client<'_>, resource: &str, values: Value) -> Value {
    let (status, row) = client.create(resource, values).await.unwrap();
    assert_eq!(status.as_u16(), 201, "{resource}: {row}");
    row
}

async fn run(
    client: &Client<'_>,
    resource: &str,
    action: &str,
    id: &Value,
    input: Value,
) -> (u16, String) {
    let ids = [serde_json::from_value(id.clone()).unwrap()];
    let (status, result) = client
        .action(
            resource,
            action,
            ActionRequest {
                ids: &ids,
                input: input.as_object().cloned().unwrap_or_else(Map::new),
                confirmation: "",
            },
        )
        .await
        .unwrap();
    (status.as_u16(), result.to_string())
}

#[tokio::test]
#[serial]
async fn every_list_of_every_panel_loads() {
    request::<App, _, _>(|_, ctx| async move {
        let pid = seeded(&ctx).await;
        let panels: [(ActiveAdmin, &[&str]); 5] = [
            (
                saas::panel(),
                &[
                    "accounts",
                    "payment_methods",
                    "usage_metrics",
                    "plans",
                    "plan_features",
                    "subscriptions",
                    "saas_invoices",
                    "saas_payments",
                    "subscription_events",
                    "staff",
                ],
            ),
            (
                hr::panel(),
                &[
                    "employees",
                    "departments",
                    "positions",
                    "contracts",
                    "employee_documents",
                    "attendances",
                    "leave_requests",
                    "work_schedules",
                    "payrolls",
                    "performance_reviews",
                ],
            ),
            (
                cms::panel(),
                &[
                    "posts",
                    "pages",
                    "post_comments",
                    "assets",
                    "authors",
                    "post_categories",
                    "tags",
                ],
            ),
            (
                erp::panel(),
                &[
                    "purchase_orders",
                    "suppliers",
                    "inventory_levels",
                    "receipts",
                    "issues",
                    "transfers",
                    "adjustments",
                    "inventory_transactions",
                    "skus",
                    "warehouses",
                    "purchase_order_items",
                ],
            ),
            (
                education::panel(),
                &[
                    "students",
                    "teachers",
                    "courses",
                    "subjects",
                    "semesters",
                    "classes",
                    "class_schedules",
                    "enrollments",
                    "attendance_records",
                    "exams",
                    "grades",
                    "certificates",
                    "tuition_payments",
                ],
            ),
        ];
        for (panel, resources) in panels {
            let client = mount(panel, &ctx, pid);
            for resource in resources {
                let (status, page) = client.list(resource, &[]).await.unwrap();
                assert!(status.is_success(), "{resource}: {page}");
            }
        }
    })
    .await;
}

#[tokio::test]
#[serial]
async fn the_shop_extras_load() {
    request::<App, _, _>(|_, ctx| async move {
        let pid = seeded(&ctx).await;
        let shop = mount(activeadmin_demo::admin::ecommerce::panel(), &ctx, pid);
        for resource in [
            "coupons",
            "payments",
            "shipments",
            "refunds",
            "reviews",
            "stock_movements",
            "products",
        ] {
            first(&shop, resource, &[]).await;
        }
    })
    .await;
}

#[tokio::test]
#[serial]
async fn workflows_keep_their_rules() {
    request::<App, _, _>(|_, ctx| async move {
        let pid = seeded(&ctx).await;

        // SaaS: paying a failed invoice, and no second time.
        let billing = mount(saas::panel(), &ctx, pid);
        let invoice = first(&billing, "saas_invoices", &[("scope", "unpaid")]).await;
        let (status, result) = run(&billing, "saas_invoices", "paid", &invoice["id"], json!({})).await;
        assert_eq!(status, 200, "{result}");
        let (status, result) = run(&billing, "saas_invoices", "paid", &invoice["id"], json!({})).await;
        assert_ne!(status, 200, "{result}");

        // HR: more leave than is left is refused.
        let people = mount(hr::panel(), &ctx, pid);
        let employee = first(&people, "employees", &[]).await;
        let long = create(
            &people,
            "leave_requests",
            json!({ "employee_id": employee["id"], "starts_on": "2027-03-01", "ends_on": "2027-04-30" }),
        )
        .await;
        let (status, result) = run(&people, "leave_requests", "approve", &long["id"], json!({})).await;
        assert!(status != 200 && result.contains("days of leave"), "{result}");
        let (status, result) = run(&people, "employees", "check_in", &employee["id"], json!({})).await;
        assert_eq!(status, 200, "{result}");
        let (status, result) = run(&people, "employees", "check_in", &employee["id"], json!({})).await;
        assert_ne!(status, 200, "{result}");
        let (status, result) =
            run(&people, "employees", "payroll", &employee["id"], json!({ "month": "2027-01" })).await;
        assert_eq!(status, 200, "{result}");

        // CMS: a draft goes through review.
        let site = mount(cms::panel(), &ctx, pid);
        let author = first(&site, "authors", &[]).await;
        let category = first(&site, "post_categories", &[]).await;
        let post = create(
            &site,
            "posts",
            json!({ "title": "Xin chào", "author_id": author["id"], "category_id": category["id"] }),
        )
        .await;
        assert_eq!(post["status"], "draft", "{post}");
        for action in ["submit", "approve"] {
            let (status, result) = run(&site, "posts", action, &post["id"], json!({})).await;
            assert_eq!(status, 200, "{action}: {result}");
        }

        // ERP: stock never goes below zero.
        let stock = mount(erp::panel(), &ctx, pid);
        let warehouse = first(&stock, "warehouses", &[]).await;
        let sku = first(&stock, "skus", &[]).await;
        let issue = create(
            &stock,
            "issues",
            json!({ "warehouse_id": warehouse["id"], "variant_id": sku["id"], "quantity": 100_000 }),
        )
        .await;
        let (status, result) = run(&stock, "issues", "post", &issue["id"], json!({})).await;
        assert!(status != 200 && result.contains("in stock"), "{result}");
        let receipt = create(
            &stock,
            "receipts",
            json!({ "warehouse_id": warehouse["id"], "variant_id": sku["id"], "quantity": 5 }),
        )
        .await;
        let (status, result) = run(&stock, "receipts", "post", &receipt["id"], json!({})).await;
        assert_eq!(status, 200, "{result}");

        // Education: a full class takes nobody else.
        let school = mount(education::panel(), &ctx, pid);
        let waiting = first(&school, "enrollments", &[("scope", "pending")]).await;
        let (status, result) =
            run(&school, "enrollments", "approve", &waiting["id"], json!({})).await;
        assert_eq!(status, 200, "{result}");
        let (status, result) =
            run(&school, "enrollments", "enroll", &waiting["id"], json!({})).await;
        assert_eq!(status, 200, "{result}");
        let course = first(&school, "courses", &[]).await;
        let semester = first(&school, "semesters", &[]).await;
        let teacher = first(&school, "teachers", &[]).await;
        let tiny = create(
            &school,
            "classes",
            json!({ "name": "Tiny", "course_id": course["id"], "semester_id": semester["id"], "teacher_id": teacher["id"], "capacity": 1 }),
        )
        .await;
        let students = school.list("students", &[]).await.unwrap().1;
        let students = students["items"].as_array().or_else(|| students["rows"].as_array()).unwrap().clone();
        let mut statuses = Vec::new();
        for student in &students[..2] {
            let row = create(&school, "enrollments", json!({ "class_id": tiny["id"], "student_id": student["id"] })).await;
            statuses.push(run(&school, "enrollments", "approve", &row["id"], json!({})).await);
        }
        assert_eq!(statuses[0].0, 200, "{statuses:?}");
        assert!(statuses[1].1.contains("full"), "{statuses:?}");
    })
    .await;
}
