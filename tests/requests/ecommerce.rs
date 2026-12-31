use activeadmin::testing::{ActionRequest, Client};
use activeadmin_demo::{
    admin::ecommerce,
    app::App,
    models::{
        _entities::{order_items, orders},
        users,
    },
};
use loco_rs::{app::AppContext, task::Task, testing::prelude::*};
use sea_orm::{ActiveModelTrait, EntityTrait, IntoActiveModel, Set};
use serde_json::{json, Value};
use serial_test::serial;

async fn client<'a>(ctx: &'a AppContext, role: Option<&str>) -> Client<'a> {
    let user = users::Model::create_with_password(
        &ctx.db,
        &users::RegisterParams {
            email: format!("{}@example.com", role.unwrap_or("nobody")),
            password: "12341234".into(),
            name: "Tester".into(),
        },
    )
    .await
    .unwrap();
    // The client borrows the ID for as long as it lives.
    let pid: &'static str = user.pid.to_string().leak();
    let mut user = user.into_active_model();
    user.role = Set(role.map(Into::into));
    user.update(&ctx.db).await.unwrap();
    Client::mount(ecommerce::panel(), ctx).unwrap().as_user(pid)
}

async fn create(client: &Client<'_>, resource: &str, values: Value) -> Value {
    let (status, row) = client.create(resource, values).await.unwrap();
    assert_eq!(status.as_u16(), 201, "{resource}: {row}");
    row
}

async fn show(client: &Client<'_>, resource: &str, id: &Value) -> Value {
    let (status, page) = client.list(resource, &[]).await.unwrap();
    assert!(status.is_success(), "{page}");
    let rows = page["items"].as_array().or_else(|| page["rows"].as_array());
    rows.and_then(|rows| rows.iter().find(|row| row["id"] == *id))
        .unwrap_or_else(|| panic!("no {resource} {id} in {page}"))
        .clone()
}

async fn run(client: &Client<'_>, action: &str, order: &Value) -> (u16, Value) {
    let ids = [serde_json::from_value(order.clone()).unwrap()];
    let (status, result) = client
        .action(
            "orders",
            action,
            ActionRequest {
                ids: &ids,
                input: Default::default(),
                confirmation: "",
            },
        )
        .await
        .unwrap();
    (status.as_u16(), result)
}

/// A variant with `stock` left, priced 100 000, and a customer.
async fn catalog(admin: &Client<'_>, stock: i64) -> (Value, Value) {
    let category = create(admin, "categories", json!({ "name": "Shirts" })).await;
    let product = create(
        admin,
        "products",
        json!({ "name": "Tee", "category_id": category["id"], "active": true }),
    )
    .await;
    let variant = create(
        admin,
        "product_variants",
        json!({ "product_id": product["id"], "sku": "TEE-M", "price": 100_000, "stock": stock }),
    )
    .await;
    let customer = create(
        admin,
        "customers",
        json!({ "name": "Ann", "email": "ann@example.com" }),
    )
    .await;
    (variant["id"].clone(), customer["id"].clone())
}

async fn order(client: &Client<'_>, customer: &Value, variant: &Value, quantity: i64) -> Value {
    create(
        client,
        "orders",
        json!({
            "customer_id": customer,
            "discount": 50_000,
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
async fn an_order_is_priced_confirmed_and_cancelled() {
    request::<App, _, _>(|_, ctx| async move {
        let admin = client(&ctx, Some("admin")).await;
        let (variant, customer) = catalog(&admin, 5).await;
        let id = order(&admin, &customer, &variant, 3).await;

        let row = show(&admin, "orders", &id).await;
        assert_eq!(row["status"], "pending", "{row}");
        assert_eq!(row["subtotal"], 300_000, "{row}");
        // 10% on what is left after the discount.
        assert_eq!(row["tax"], 25_000, "{row}");
        assert_eq!(row["total"], 275_000, "{row}");

        let (status, result) = run(&admin, "ship", &id).await;
        assert_ne!(status, 200, "shipping a pending order: {result}");

        let (status, result) = run(&admin, "confirm", &id).await;
        assert_eq!(status, 200, "{result}");
        assert_eq!(show(&admin, "product_variants", &variant).await["stock"], 2);

        let (status, result) = run(&admin, "cancel", &id).await;
        assert_eq!(status, 200, "{result}");
        assert_eq!(show(&admin, "product_variants", &variant).await["stock"], 5);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn an_order_without_enough_stock_stays_pending() {
    request::<App, _, _>(|_, ctx| async move {
        let admin = client(&ctx, Some("admin")).await;
        let (variant, customer) = catalog(&admin, 2).await;
        let id = order(&admin, &customer, &variant, 3).await;

        let (status, result) = run(&admin, "confirm", &id).await;
        assert_ne!(status, 200, "{result}");
        assert!(result.to_string().contains("not enough stock"), "{result}");
        assert_eq!(show(&admin, "orders", &id).await["status"], "pending");
        assert_eq!(show(&admin, "product_variants", &variant).await["stock"], 2);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn each_role_may_do_its_own_part() {
    request::<App, _, _>(|_, ctx| async move {
        let admin = client(&ctx, Some("admin")).await;
        let (variant, customer) = catalog(&admin, 5).await;
        let staff = client(&ctx, Some("staff")).await;
        let viewer = client(&ctx, Some("viewer")).await;
        let nobody = client(&ctx, None).await;

        let id = order(&staff, &customer, &variant, 1).await;
        let (status, row) = staff
            .create("categories", json!({ "name": "Hats" }))
            .await
            .unwrap();
        assert_eq!(status.as_u16(), 403, "{row}");

        let (status, row) = viewer
            .create(
                "customers",
                json!({ "name": "Bo", "email": "bo@example.com" }),
            )
            .await
            .unwrap();
        assert_eq!(status.as_u16(), 403, "{row}");
        let (status, result) = run(&viewer, "confirm", &id).await;
        assert_ne!(status, 200, "{result}");
        assert_eq!(show(&viewer, "orders", &id).await["status"], "pending");

        let (status, rows) = nobody.list("orders", &[]).await.unwrap();
        assert_eq!(status.as_u16(), 403, "{rows}");

        let (status, result) = run(&staff, "confirm", &id).await;
        assert_eq!(status, 200, "{result}");
    })
    .await;
}

#[tokio::test]
#[serial]
async fn seeded_orders_add_up_and_show() {
    request::<App, _, _>(|_, ctx| async move {
        let task = activeadmin_demo::tasks::seed_demo::SeedDemo;
        task.run(&ctx, &Default::default()).await.unwrap();
        // A second run adds nothing.
        task.run(&ctx, &Default::default()).await.unwrap();

        let orders = orders::Entity::find().all(&ctx.db).await.unwrap();
        assert_eq!(orders.len(), 500);
        let lines = order_items::Entity::find().all(&ctx.db).await.unwrap();
        for order in &orders {
            let subtotal: i64 = lines
                .iter()
                .filter(|line| line.order_id == order.id)
                .map(|line| line.line_total)
                .sum();
            let taxed = subtotal - order.discount;
            assert_eq!(order.subtotal, subtotal, "{}", order.code);
            assert_eq!(order.total, taxed + taxed * 10 / 100, "{}", order.code);
        }

        let admin = client(&ctx, Some("admin")).await;
        for resource in ["orders", "products", "product_variants", "customers"] {
            let (status, page) = admin.list(resource, &[]).await.unwrap();
            assert!(status.is_success(), "{resource}: {page}");
        }
    })
    .await;
}
