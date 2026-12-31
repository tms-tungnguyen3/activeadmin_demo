//! What the public demo does to itself.

use activeadmin_demo::{
    app::App,
    models::{
        _entities::{admin_comments, admin_notifications, orders, users as accounts},
        users,
    },
    seed,
};
use loco_rs::testing::prelude::*;
use sea_orm::{EntityTrait, PaginatorTrait};
use serde_json::json;
use serial_test::serial;

#[tokio::test]
#[serial]
async fn a_reset_puts_the_data_and_the_accounts_back() {
    request::<App, _, _>(|request, ctx| async move {
        seed::reset(&ctx).await.unwrap();
        let orders_seeded = orders::Entity::find().count(&ctx.db).await.unwrap();
        users::Model::create_with_password(
            &ctx.db,
            &users::RegisterParams {
                email: "stranger@example.com".into(),
                password: "12341234".into(),
                name: "Stranger".into(),
            },
        )
        .await
        .unwrap();

        seed::reset(&ctx).await.unwrap();
        assert_eq!(
            orders::Entity::find().count(&ctx.db).await.unwrap(),
            orders_seeded
        );
        assert_eq!(accounts::Entity::find().count(&ctx.db).await.unwrap(), 3);
        for count in [
            admin_comments::Entity::find().count(&ctx.db).await.unwrap(),
            admin_notifications::Entity::find()
                .count(&ctx.db)
                .await
                .unwrap(),
        ] {
            assert!(count > 0);
        }

        for email in seed::ACCOUNTS {
            let response = request
                .post("/api/auth/login")
                .json(&json!({ "email": email, "password": seed::password() }))
                .await;
            assert_eq!(response.status_code(), 200, "{email}");
        }
        let response = request
            .post("/api/auth/register")
            .json(&json!({ "email": "a@b.test", "password": "12341234", "name": "Ann" }))
            .await;
        assert_eq!(response.status_code(), 404);
    })
    .await;
}
