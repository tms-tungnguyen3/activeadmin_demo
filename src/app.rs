use async_trait::async_trait;
use loco_rs::{
    app::{AppContext, Hooks, Initializer},
    bgworker::{BackgroundWorker, Queue},
    boot::{create_app, BootResult, StartMode},
    config::Config,
    controller::AppRoutes,
    db::{self, truncate_table},
    environment::Environment,
    storage::{self, Storage},
    task::Tasks,
    Result,
};
use migration::{Migrator, MigratorTrait};
use std::path::Path;

#[allow(unused_imports)]
use crate::{controllers, models::_entities::users, tasks, workers::downloader::DownloadWorker};

/// Fills the database on start and, for a public demo, again every few hours.
async fn keep_data(ctx: AppContext) {
    if let Err(error) = crate::seed::on_boot(&ctx).await {
        tracing::error!(%error, "couldn't seed the demo data");
    }
    let Some(hours) = crate::seed::reset_hours() else {
        return;
    };
    loop {
        tokio::time::sleep(std::time::Duration::from_secs(hours * 3600)).await;
        if let Err(error) = crate::seed::reset(&ctx).await {
            tracing::error!(%error, "couldn't reset the demo data");
        }
    }
}

pub struct App;
#[async_trait]
impl Hooks for App {
    async fn after_routes(router: axum::Router, ctx: &AppContext) -> Result<axum::Router> {
        let router = crate::admin::mount(router, ctx)?;
        Ok(router.layer(axum::middleware::from_fn(crate::admin::say::layer)))
    }

    /// Uploaded pictures go to `uploads/`.
    async fn after_context(ctx: AppContext) -> Result<AppContext> {
        let store = storage::drivers::local::new_with_prefix("uploads")?;
        let ctx: AppContext = ctx
            .into_builder()
            .storage(Storage::single(store).into())
            .build();
        // Tests make their own database.
        if ctx.environment == Environment::Test {
            return Ok(ctx);
        }
        Migrator::up(&ctx.db, None).await?;
        // Seeding runs beside the server: over a far database it takes long
        // enough for a host to give up waiting for the port.
        let ctx_for_data = ctx.clone();
        tokio::spawn(async move { keep_data(ctx_for_data).await });
        Ok(ctx)
    }

    fn app_name() -> &'static str {
        env!("CARGO_CRATE_NAME")
    }

    fn app_version() -> String {
        format!(
            "{} ({})",
            env!("CARGO_PKG_VERSION"),
            option_env!("BUILD_SHA")
                .or(option_env!("GITHUB_SHA"))
                .unwrap_or("dev")
        )
    }

    async fn boot(
        mode: StartMode,
        environment: &Environment,
        config: Config,
    ) -> Result<BootResult> {
        create_app::<Self, Migrator>(mode, environment, config).await
    }

    async fn initializers(_ctx: &AppContext) -> Result<Vec<Box<dyn Initializer>>> {
        Ok(vec![])
    }

    fn routes(_ctx: &AppContext) -> AppRoutes {
        AppRoutes::with_default_routes() // controller routes below
            .add_route(controllers::auth::routes())
    }
    async fn connect_workers(ctx: &AppContext, queue: &Queue) -> Result<()> {
        queue.register(DownloadWorker::build(ctx)).await?;
        Ok(())
    }

    #[allow(unused_variables)]
    fn register_tasks(tasks: &mut Tasks) {
        // tasks-inject (do not remove)
        tasks.register(tasks::user_create::UserCreate);
        tasks.register(tasks::user_delete::UserDelete);
        tasks.register(tasks::seed_demo::SeedDemo);
        tasks.register(tasks::seed_history::SeedHistory);
        tasks.register(tasks::daily::Daily);
    }
    async fn truncate(ctx: &AppContext) -> Result<()> {
        use crate::models::_entities::{
            categories, customers, order_items, orders, product_variants, products,
        };
        // Children first, so no row is left pointing at a deleted one.
        truncate_table(&ctx.db, order_items::Entity).await?;
        truncate_table(&ctx.db, orders::Entity).await?;
        truncate_table(&ctx.db, customers::Entity).await?;
        truncate_table(&ctx.db, product_variants::Entity).await?;
        truncate_table(&ctx.db, products::Entity).await?;
        truncate_table(&ctx.db, categories::Entity).await?;
        truncate_table(&ctx.db, users::Entity).await?;
        Ok(())
    }
    async fn seed(ctx: &AppContext, base: &Path) -> Result<()> {
        db::seed::<users::ActiveModel>(&ctx.db, &base.join("users.yaml").display().to_string())
            .await?;
        Ok(())
    }
}
