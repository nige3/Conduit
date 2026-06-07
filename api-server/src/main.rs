use axum::{
    routing::{get, post, delete},
    Router,
};
use std::net::SocketAddr;
use tower::ServiceBuilder;
use tower_http::{cors::CorsLayer, trace::TraceLayer};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

mod config;
mod db;
mod error;
mod handlers;
mod metrics;
mod models;
mod policy;
mod auth;
mod audit;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Initialize tracing (supports structured JSON logging when enabled)
    let rust_log = std::env::var("RUST_LOG").unwrap_or_else(|_| "info".into());
    let structured = std::env::var("STRUCTURED_LOGGING").unwrap_or_else(|_| "false".into());
    let fmt_layer = tracing_subscriber::fmt::layer();
    let fmt_layer = if structured.to_lowercase() == "true" {
        fmt_layer.json()
    } else {
        fmt_layer
    };

    tracing_subscriber::registry()
        .with(tracing_subscriber::EnvFilter::new(rust_log))
        .with(fmt_layer)
        .init();

    // Load configuration
    let config = config::Config::from_env()?;

    // Initialize database
    let db_pool = db::init_db(&config.database_url).await?;

    // Build the application
    let app = main_app(db_pool.clone(), config.clone()).await?;

    let addr = SocketAddr::from(([0, 0, 0, 0], config.bind_port));
    tracing::info!("Starting server on {}", addr);
    axum::Server::bind(&addr)
        .serve(app.into_make_service())
        .await?;

    Ok(())
}

pub async fn main_app(db_pool: sqlx::PgPool, config: config::Config) -> Result<Router, Box<dyn std::error::Error>> {
    let app = Router::new()
        .route("/health", get(handlers::health))
        .route("/metrics", get(handlers::metrics))
        .route("/api/v1/auth/oidc/callback", post(handlers::auth_oidc_callback))
        .route("/api/v1/devices/enroll", post(handlers::devices_enroll))
        .route("/api/v1/policies", post(handlers::policies_create))
        .route("/api/v1/connectors/register", post(handlers::connectors_register))
        .route("/api/v1/connectors/:id/peers", get(handlers::connectors_peers))
        .route("/api/v1/updates/latest", get(handlers::updates_latest))
        .route("/api/v1/admin/peers", post(handlers::admin_add_peer))
        .route("/api/v1/admin/peers", delete(handlers::admin_remove_peer))
        .route("/api/v1/admin/updates", get(handlers::admin_list_updates))
        .route("/api/v1/admin/updates", post(handlers::admin_add_update))
        .route("/api/v1/admin/updates/deactivate", post(handlers::admin_deactivate_update))
        .route("/api/v1/decisions/evaluate", post(handlers::decisions_evaluate))
        .layer(
            ServiceBuilder::new()
                .layer(TraceLayer::new_for_http())
                .layer(CorsLayer::permissive())
        )
        .with_state(AppState { db_pool, config });

    Ok(app)
}

#[derive(Clone)]
pub struct AppState {
    pub db_pool: sqlx::PgPool,
    pub config: config::Config,
}