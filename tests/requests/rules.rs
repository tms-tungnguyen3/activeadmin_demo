//! The rules that join one part of the business to another.

use activeadmin::{
    testing::{ActionRequest, Client},
    ActiveAdmin,
};
use activeadmin_demo::{
    admin::{cms, ecommerce, education, erp, hr, saas},
    app::App,
    models::{
        _entities::{
            payments, posts, product_variants, refunds, saas_invoices, subscriptions,
            tuition_payments,
        },
        users,
    },
    tasks::{daily::Daily, seed_demo::SeedDemo},
};
use chrono::{Datelike, Duration, Utc};
use loco_rs::{app::AppContext, task::Task, testing::prelude::*};
use sea_orm::{
    ActiveModelTrait, ColumnTrait, EntityTrait, IntoActiveModel, PaginatorTrait, QueryFilter, Set,
};
use serde_json::{json, Value};
use serial_test::serial;

async fn boss(ctx: &AppContext) -> &'static str {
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

fn mount<'a>(panel: ActiveAdmin, ctx: &'a AppContext, pid: &'a str) -> Client<'a> {
    Client::mount(panel, ctx).unwrap().as_user(pid)
}

async fn create(client: &Client<'_>, resource: &str, values: Value) -> Value {
    let (status, row) = client.create(resource, values).await.unwrap();
    assert_eq!(status.as_u16(), 201, "{resource}: {row}");
    row
}

/// Runs an action and says whether it was accepted, and its answer.
async fn run(client: &Client<'_>, resource: &str, action: &str, id: &Value) -> (bool, String) {
    let ids = [serde_json::from_value(id.clone()).unwrap()];
    let (status, result) = client
        .action(
            resource,
            action,
            ActionRequest {
                ids: &ids,
                input: Default::default(),
                confirmation: "",
            },
        )
        .await
        .unwrap();
    (status.is_success(), result.to_string())
}

async fn ok(client: &Client<'_>, resource: &str, action: &str, id: &Value) {
    let (done, result) = run(client, resource, action, id).await;
    assert!(done, "{resource} {action}: {result}");
}

async fn stock(ctx: &AppContext, variant: &Value) -> i64 {
    product_variants::Entity::find_by_id(variant.as_i64().unwrap())
        .one(&ctx.db)
        .await
        .unwrap()
        .unwrap()
        .stock
}

async fn payment(ctx: &AppContext, order: &Value) -> payments::Model {
    payments::Entity::find()
        .filter(payments::Column::OrderId.eq(order.as_i64().unwrap()))
        .one(&ctx.db)
        .await
        .unwrap()
        .expect("the order has a bill")
}

/// A variant with 5 in stock and a customer.
async fn catalog(shop: &Client<'_>) -> (Value, Value) {
    let category = create(shop, "categories", json!({ "name": "Shirts" })).await;
    let product = create(
        shop,
        "products",
        json!({ "name": "Tee", "category_id": category["id"], "active": true }),
    )
    .await;
    let variant = create(
        shop,
        "product_variants",
        json!({ "product_id": product["id"], "sku": "TEE-M", "price": 100_000, "stock": 5 }),
    )
    .await;
    let customer = create(
        shop,
        "customers",
        json!({ "name": "Ann", "email": "ann@example.com" }),
    )
    .await;
    (variant["id"].clone(), customer["id"].clone())
}

async fn order(shop: &Client<'_>, customer: &Value, variant: &Value, quantity: i64) -> Value {
    create(
        shop,
        "orders",
        json!({
            "customer_id": customer,
            "discount": 0,
            "_nested": [{
                "resource": "order_items",
                "key": "order_id",
                "rows": [{ "values": { "variant_id": variant, "quantity": quantity } }]
            }]
        }),
    )
    .await["id"]
        .clone()
}

#[tokio::test]
#[serial]
async fn the_shop_and_the_warehouses_share_one_stock() {
    request::<App, _, _>(|_, ctx| async move {
        let pid = boss(&ctx).await;
        let shop = mount(ecommerce::panel(), &ctx, pid);
        let warehouses = mount(erp::panel(), &ctx, pid);
        let (variant, customer) = catalog(&shop).await;
        let second = create(
            &warehouses,
            "warehouses",
            json!({ "name": "Second", "city": "Huế" }),
        )
        .await;

        let receipt = create(
            &warehouses,
            "receipts",
            json!({ "warehouse_id": second["id"], "variant_id": variant, "quantity": 4 }),
        )
        .await;
        ok(&warehouses, "receipts", "post", &receipt["id"]).await;
        assert_eq!(stock(&ctx, &variant).await, 9);

        // More than either warehouse holds, less than both.
        let id = order(&shop, &customer, &variant, 7).await;
        ok(&shop, "orders", "confirm", &id).await;
        assert_eq!(stock(&ctx, &variant).await, 2);
        ok(&shop, "orders", "cancel", &id).await;
        assert_eq!(stock(&ctx, &variant).await, 9);

        // The second warehouse got its own units back.
        let issue = create(
            &warehouses,
            "issues",
            json!({ "warehouse_id": second["id"], "variant_id": variant, "quantity": 4 }),
        )
        .await;
        ok(&warehouses, "issues", "post", &issue["id"]).await;
        assert_eq!(stock(&ctx, &variant).await, 5);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn money_follows_the_order() {
    request::<App, _, _>(|_, ctx| async move {
        let pid = boss(&ctx).await;
        let shop = mount(ecommerce::panel(), &ctx, pid);
        let (variant, customer) = catalog(&shop).await;

        // A bank order waits for its money.
        let id = order(&shop, &customer, &variant, 1).await;
        let bill = payment(&ctx, &id).await;
        assert_eq!((bill.method.as_str(), bill.amount), ("cod", 110_000));
        let mut bank = bill.clone().into_active_model();
        bank.method = Set("bank".into());
        bank.update(&ctx.db).await.unwrap();
        ok(&shop, "orders", "confirm", &id).await;
        ok(&shop, "orders", "process", &id).await;
        let (done, result) = run(&shop, "orders", "ship", &id).await;
        assert!(!done && result.contains("not paid"), "{result}");
        ok(&shop, "payments", "paid", &json!(bill.id)).await;
        ok(&shop, "orders", "ship", &id).await;

        // Refunding it owes the money back, and paying that closes the payment.
        ok(&shop, "orders", "refund", &id).await;
        let refund = refunds::Entity::find().one(&ctx.db).await.unwrap().unwrap();
        assert_eq!(refund.amount, 110_000);
        ok(&shop, "refunds", "approve", &json!(refund.id)).await;
        ok(&shop, "refunds", "pay", &json!(refund.id)).await;
        assert_eq!(payment(&ctx, &id).await.status, "refunded");

        // Cash is collected on delivery.
        let id = order(&shop, &customer, &variant, 1).await;
        for action in ["confirm", "process", "ship", "deliver"] {
            ok(&shop, "orders", action, &id).await;
        }
        assert_eq!(payment(&ctx, &id).await.status, "paid");

        // A cancelled order's bill is closed.
        let id = order(&shop, &customer, &variant, 1).await;
        ok(&shop, "orders", "cancel", &id).await;
        assert_eq!(payment(&ctx, &id).await.status, "failed");
    })
    .await;
}

#[tokio::test]
#[serial]
async fn the_daily_task_does_what_has_come_due_once() {
    request::<App, _, _>(|_, ctx| async move {
        SeedDemo.run(&ctx, &Default::default()).await.unwrap();
        let today = Utc::now().date_naive();

        let post = posts::Entity::find()
            .filter(posts::Column::Status.eq("scheduled"))
            .one(&ctx.db)
            .await
            .unwrap()
            .unwrap();
        let mut due = post.clone().into_active_model();
        due.publish_at = Set(Some((Utc::now() - Duration::hours(1)).fixed_offset()));
        due.update(&ctx.db).await.unwrap();

        let active = subscriptions::Entity::find()
            .filter(subscriptions::Column::Status.eq("active"))
            .one(&ctx.db)
            .await
            .unwrap()
            .unwrap();
        let mut renewing = active.clone().into_active_model();
        renewing.renews_on = Set(Some(today));
        renewing.update(&ctx.db).await.unwrap();

        Daily.run(&ctx, &Default::default()).await.unwrap();
        let invoices = saas_invoices::Entity::find().count(&ctx.db).await.unwrap();
        Daily.run(&ctx, &Default::default()).await.unwrap();
        assert_eq!(
            saas_invoices::Entity::find().count(&ctx.db).await.unwrap(),
            invoices
        );

        let post = posts::Entity::find_by_id(post.id)
            .one(&ctx.db)
            .await
            .unwrap()
            .unwrap();
        assert_eq!(post.status, "published");
        let renewed = subscriptions::Entity::find_by_id(active.id)
            .one(&ctx.db)
            .await
            .unwrap()
            .unwrap();
        assert!(renewed.renews_on.unwrap() > today);
        let late = tuition_payments::Entity::find()
            .filter(tuition_payments::Column::Status.eq("unpaid"))
            .filter(tuition_payments::Column::DueOn.lt(today))
            .count(&ctx.db)
            .await
            .unwrap();
        assert_eq!(late, 0);

        // The other panels still list what the task touched.
        let pid = boss(&ctx).await;
        for (panel, resource) in [
            (cms::panel(), "posts"),
            (saas::panel(), "saas_invoices"),
            (education::panel(), "tuition_payments"),
        ] {
            let client = mount(panel, &ctx, pid);
            let (status, page) = client.list(resource, &[]).await.unwrap();
            assert!(status.is_success(), "{resource}: {page}");
        }
    })
    .await;
}

#[tokio::test]
#[serial]
async fn hr_keeps_leave_contracts_and_pay_consistent() {
    request::<App, _, _>(|_, ctx| async move {
        let pid = boss(&ctx).await;
        let people = mount(hr::panel(), &ctx, pid);
        let department = create(&people, "departments", json!({ "name": "Ops" })).await;
        let position = create(&people, "positions", json!({ "title": "Clerk", "level": "junior" })).await;
        let schedule = create(
            &people,
            "work_schedules",
            json!({ "name": "Day", "starts_at": "09:00", "ends_at": "18:00" }),
        )
        .await;
        let employee = create(
            &people,
            "employees",
            json!({
                "name": "Bo", "email": "bo@company.test", "hired_on": "2025-01-01",
                "department_id": department["id"], "position_id": position["id"],
                "schedule_id": schedule["id"], "salary": 22_000_000, "leave_days": 12,
            }),
        )
        .await;
        let today = Utc::now().date_naive();
        let leave = |from: i64, to: i64| {
            json!({
                "employee_id": employee["id"],
                "starts_on": (today + Duration::days(from)).to_string(),
                "ends_on": (today + Duration::days(to)).to_string(),
            })
        };

        let first = create(&people, "leave_requests", leave(0, 2)).await;
        ok(&people, "leave_requests", "approve", &first["id"]).await;
        let second = create(&people, "leave_requests", leave(2, 6)).await;
        let (done, result) = run(&people, "leave_requests", "approve", &second["id"]).await;
        assert!(!done && result.contains("overlaps"), "{result}");
        let (done, result) = run(&people, "employees", "check_in", &employee["id"]).await;
        assert!(!done && result.contains("on approved leave"), "{result}");
        ok(&people, "leave_requests", "call_off", &first["id"]).await;
        ok(&people, "employees", "check_in", &employee["id"]).await;
        let after = first_row(&people, "employees").await;
        assert_eq!(after["leave_days"], 12, "{after}");

        for expected in [true, false] {
            let contract = create(
                &people,
                "contracts",
                json!({ "employee_id": employee["id"], "kind": "fixed", "starts_on": "2025-01-01" }),
            )
            .await;
            let (done, result) = run(&people, "contracts", "activate", &contract["id"]).await;
            assert_eq!(done, expected, "{result}");
        }

        // A holiday is no leave day, and unpaid leave uses none.
        let monday = today + Duration::days(21 - i64::from(today.weekday().num_days_from_monday()));
        create(&people, "holidays", json!({ "day": monday.to_string(), "name": "Day off" })).await;
        let from = (monday - today).num_days();
        let mut asked = leave(from, from + 1);
        asked["kind"] = json!("unpaid");
        let unpaid = create(&people, "leave_requests", asked).await;
        assert_eq!(unpaid["days"], 1, "{unpaid}");
        ok(&people, "leave_requests", "approve", &unpaid["id"]).await;
        assert_eq!(first_row(&people, "employees").await["leave_days"], 12);

        // A month with no attendance and no leave is not paid.
        let ids = [serde_json::from_value(employee["id"].clone()).unwrap()];
        let (status, result) = people
            .action(
                "employees",
                "payroll",
                ActionRequest {
                    ids: &ids,
                    input: json!({ "month": "2025-03" }).as_object().unwrap().clone(),
                    confirmation: "",
                },
            )
            .await
            .unwrap();
        assert!(status.is_success(), "{result}");
        let pay = first_row(&people, "payrolls").await;
        assert_eq!(pay["deduction"], 22_000_000, "{pay}");
        assert_eq!(pay["net"], 0, "{pay}");
    })
    .await;
}

async fn first_row(client: &Client<'_>, resource: &str) -> Value {
    let (status, page) = client.list(resource, &[]).await.unwrap();
    assert!(status.is_success(), "{resource}: {page}");
    let rows = page["items"].as_array().or_else(|| page["rows"].as_array());
    rows.and_then(|rows| rows.first()).unwrap().clone()
}
