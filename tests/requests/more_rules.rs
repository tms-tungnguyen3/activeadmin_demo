//! Partial receipts, plan changes, withdrawals and who may do what.

use activeadmin::{
    testing::{ActionRequest, Client},
    ActiveAdmin,
};
use activeadmin_demo::{
    admin::{cms, education, erp, hr, saas},
    app::App,
    models::{
        _entities::{
            product_variants, purchase_orders, saas_invoices, subscriptions, tuition_payments,
        },
        users,
    },
    tasks::seed_demo::SeedDemo,
};
use chrono::{Duration, Utc};
use loco_rs::{app::AppContext, task::Task, testing::prelude::*};
use sea_orm::{
    ActiveModelTrait, ColumnTrait, EntityTrait, IntoActiveModel, QueryFilter, QueryOrder, Set,
};
use serde_json::{json, Value};
use serial_test::serial;

async fn user(ctx: &AppContext, role: &str) -> &'static str {
    let user = users::Model::create_with_password(
        &ctx.db,
        &users::RegisterParams {
            email: format!("{role}@test.example"),
            password: "12341234".into(),
            name: role.into(),
        },
    )
    .await
    .unwrap();
    let pid: &'static str = user.pid.to_string().leak();
    let mut user = user.into_active_model();
    user.role = Set(Some(role.into()));
    user.update(&ctx.db).await.unwrap();
    pid
}

fn mount<'a>(panel: ActiveAdmin, ctx: &'a AppContext, pid: &'a str) -> Client<'a> {
    Client::mount(panel, ctx).unwrap().as_user(pid)
}

async fn create(client: &Client<'_>, resource: &str, values: Value) -> Value {
    let (status, row) = client.create(resource, values).await.unwrap();
    assert_eq!(status.as_u16(), 201, "{resource}: {row}");
    row
}

async fn rows(client: &Client<'_>, resource: &str, query: &[(&str, &str)]) -> Vec<Value> {
    let (status, page) = client.list(resource, query).await.unwrap();
    assert!(status.is_success(), "{resource}: {page}");
    let rows = page["items"].as_array().or_else(|| page["rows"].as_array());
    rows.cloned().unwrap_or_default()
}

async fn run(
    client: &Client<'_>,
    resource: &str,
    action: &str,
    id: &Value,
    input: Value,
) -> (bool, String) {
    let ids = [serde_json::from_value(id.clone()).unwrap()];
    let (status, result) = client
        .action(
            resource,
            action,
            ActionRequest {
                ids: &ids,
                input: input.as_object().cloned().unwrap_or_default(),
                confirmation: "",
            },
        )
        .await
        .unwrap();
    (status.is_success(), result.to_string())
}

async fn ok(client: &Client<'_>, resource: &str, action: &str, id: &Value, input: Value) {
    let (done, result) = run(client, resource, action, id, input).await;
    assert!(done, "{resource} {action}: {result}");
}

#[tokio::test]
#[serial]
async fn a_purchase_order_may_arrive_in_parts() {
    request::<App, _, _>(|_, ctx| async move {
        SeedDemo.run(&ctx, &Default::default()).await.unwrap();
        let pid = user(&ctx, "admin").await;
        let stock = mount(erp::panel(), &ctx, pid);
        let supplier = rows(&stock, "suppliers", &[]).await[0]["id"].clone();
        let warehouse = rows(&stock, "warehouses", &[]).await[0]["id"].clone();
        let variant = product_variants::Entity::find()
            .order_by_asc(product_variants::Column::Id)
            .one(&ctx.db)
            .await
            .unwrap()
            .unwrap();
        let order = create(
            &stock,
            "purchase_orders",
            json!({ "supplier_id": supplier, "warehouse_id": warehouse }),
        )
        .await;
        let line = create(
            &stock,
            "purchase_order_items",
            json!({ "purchase_order_id": order["id"], "variant_id": variant.id, "quantity": 10, "unit_cost": 1000 }),
        )
        .await;
        for action in ["submit", "approve"] {
            ok(&stock, "purchase_orders", action, &order["id"], json!({})).await;
        }
        let status = || async {
            purchase_orders::Entity::find_by_id(order["id"].as_i64().unwrap())
                .one(&ctx.db)
                .await
                .unwrap()
                .unwrap()
                .status
        };
        let held = || async {
            product_variants::Entity::find_by_id(variant.id)
                .one(&ctx.db)
                .await
                .unwrap()
                .unwrap()
                .stock
        };

        ok(&stock, "purchase_order_items", "receive_part", &line["id"], json!({ "units": 4 })).await;
        assert_eq!(status().await, "partial");
        assert_eq!(held().await, variant.stock + 4);
        let (done, result) = run(&stock, "purchase_order_items", "receive_part", &line["id"], json!({ "units": 7 })).await;
        assert!(!done && result.contains("only 6"), "{result}");
        ok(&stock, "purchase_orders", "receive", &order["id"], json!({})).await;
        assert_eq!(status().await, "received");
        assert_eq!(held().await, variant.stock + 10);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn a_change_of_plan_settles_the_rest_of_the_period() {
    request::<App, _, _>(|_, ctx| async move {
        let pid = user(&ctx, "admin").await;
        let billing = mount(saas::panel(), &ctx, pid);
        let account = create(&billing, "accounts", json!({ "name": "Ann", "email": "ann@co.test", "status": "active" })).await;
        let mut plans = Vec::new();
        for (name, price) in [("Small", 300_000), ("Big", 600_000)] {
            plans.push(create(&billing, "plans", json!({ "name": name, "price": price, "interval": "monthly", "seats": 1, "active": true })).await);
        }
        let row = create(&billing, "subscriptions", json!({ "account_id": account["id"], "plan_id": plans[0]["id"] })).await;
        let id = row["id"].as_i64().unwrap();
        let find = || async { subscriptions::Entity::find_by_id(id).one(&ctx.db).await.unwrap().unwrap() };
        let mut active = find().await.into_active_model();
        active.status = Set("active".into());
        active.renews_on = Set(Some(Utc::now().date_naive() + Duration::days(15)));
        active.update(&ctx.db).await.unwrap();
        let amounts = || async {
            saas_invoices::Entity::find()
                .order_by_asc(saas_invoices::Column::Id)
                .all(&ctx.db)
                .await
                .unwrap()
                .iter()
                .map(|i| i.amount)
                .collect::<Vec<_>>()
        };

        // Half a month left: half of the difference.
        ok(&billing, "subscriptions", "upgrade", &row["id"], json!({})).await;
        assert_eq!(amounts().await, [150_000]);
        ok(&billing, "subscriptions", "downgrade", &row["id"], json!({})).await;
        assert_eq!(find().await.credit, 150_000);
        // The next invoice uses the credit.
        ok(&billing, "subscriptions", "invoice", &row["id"], json!({})).await;
        assert_eq!(amounts().await, [150_000, 150_000]);
        assert_eq!(find().await.credit, 0);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn withdrawing_and_certificates_keep_their_rules() {
    request::<App, _, _>(|_, ctx| async move {
        SeedDemo.run(&ctx, &Default::default()).await.unwrap();
        let pid = user(&ctx, "admin").await;
        let school = mount(education::panel(), &ctx, pid);
        let waiting = rows(&school, "enrollments", &[("scope", "pending")]).await[0]["id"].clone();
        for action in ["approve", "enroll", "withdraw"] {
            ok(&school, "enrollments", action, &waiting, json!({})).await;
        }
        let bills = tuition_payments::Entity::find()
            .filter(tuition_payments::Column::EnrollmentId.eq(waiting.as_i64().unwrap()))
            .all(&ctx.db)
            .await
            .unwrap();
        assert!(!bills.is_empty() && bills.iter().all(|b| b.status == "canceled"));

        // A pass with no lesson attended gets no certificate.
        let enrolled = rows(&school, "classes", &[]).await;
        let course = enrolled[0]["course_id"].clone();
        let semester = enrolled[0]["semester_id"].clone();
        let teacher = enrolled[0]["teacher_id"].clone();
        let class = create(&school, "classes", json!({ "name": "New", "course_id": course, "semester_id": semester, "teacher_id": teacher, "capacity": 5 })).await;
        let student = rows(&school, "students", &[]).await[0]["id"].clone();
        let seat = create(&school, "enrollments", json!({ "class_id": class["id"], "student_id": student })).await;
        for action in ["approve", "enroll"] {
            ok(&school, "enrollments", action, &seat["id"], json!({})).await;
        }
        let grade = rows(&school, "grades", &[]).await;
        let grade = grade.iter().find(|g| g["enrollment_id"] == seat["id"]).unwrap();
        // Publish a passing mark straight in the table.
        use activeadmin_demo::models::_entities::grades;
        let mut mark = grades::Entity::find_by_id(grade["id"].as_i64().unwrap())
            .one(&ctx.db)
            .await
            .unwrap()
            .unwrap()
            .into_active_model();
        mark.total = Set(80);
        mark.status = Set("published".into());
        mark.update(&ctx.db).await.unwrap();
        let (done, result) = run(&school, "grades", "certify", &grade["id"], json!({})).await;
        assert!(!done && result.contains("attendance"), "{result}");
    })
    .await;
}

#[tokio::test]
#[serial]
async fn each_panel_keeps_staff_and_viewers_to_their_part() {
    request::<App, _, _>(|_, ctx| async move {
        SeedDemo.run(&ctx, &Default::default()).await.unwrap();
        let staff = user(&ctx, "staff").await;
        let viewer = user(&ctx, "viewer").await;

        // HR: pay is for admins only.
        let people = mount(hr::panel(), &ctx, staff);
        let employee = rows(&people, "employees", &[]).await[0].clone();
        assert!(employee.get("salary").is_none(), "{employee}");
        let (status, page) = people.list("payrolls", &[]).await.unwrap();
        assert_eq!(status.as_u16(), 403, "{page}");
        let (done, result) = run(
            &people,
            "employees",
            "payroll",
            &employee["id"],
            json!({ "month": "2026-11" }),
        )
        .await;
        assert!(!done, "{result}");

        // Set-up resources are read only for staff, everything for viewers.
        for (panel, pid, resource, values) in [
            (saas::panel(), staff, "plans", json!({ "name": "Free" })),
            (cms::panel(), viewer, "tags", json!({ "name": "new" })),
            (
                erp::panel(),
                staff,
                "warehouses",
                json!({ "name": "New", "city": "Huế" }),
            ),
            (
                education::panel(),
                viewer,
                "students",
                json!({ "name": "Bo", "email": "bo@school.test" }),
            ),
        ] {
            let client = mount(panel, &ctx, pid);
            let (status, row) = client.create(resource, values).await.unwrap();
            assert_eq!(status.as_u16(), 403, "{resource}: {row}");
            assert!(!rows(&client, resource, &[]).await.is_empty(), "{resource}");
        }

        // Rows the system makes, or that live elsewhere, aren't typed in.
        let boss = user(&ctx, "admin").await;
        for (panel, resource) in [
            (erp::panel(), "skus"),
            (erp::panel(), "inventory_levels"),
            (education::panel(), "grades"),
        ] {
            let client = mount(panel, &ctx, boss);
            let (status, row) = client.create(resource, json!({})).await.unwrap();
            assert_eq!(status.as_u16(), 403, "{resource}: {row}");
        }

        // A viewer presses no workflow button.
        let billing = mount(saas::panel(), &ctx, viewer);
        let invoice =
            rows(&billing, "saas_invoices", &[("scope", "unpaid")]).await[0]["id"].clone();
        let (done, result) = run(&billing, "saas_invoices", "paid", &invoice, json!({})).await;
        assert!(!done, "{result}");
    })
    .await;
}
