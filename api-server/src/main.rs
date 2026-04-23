use axum::{
    routing::{get, post},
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

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Initialize tracing
    tracing_subscriber::registry()
        .with(tracing_subscriber::EnvFilter::new(
            std::env::var("RUST_LOG").unwrap_or_else(|_| "info".into()),
        ))
        .with(tracing_subscriber::fmt::layer())
        .init();

    // Load configuration
    let config = config::Config::from_env()?;

    // Initialize database
    let db_pool = db::init_db(&config.database_url).await?;

    // Build the application
    let app = Router::new()
        .route("/health", get(handlers::health))
        .route("/metrics", get(handlers::metrics))
        .route("/api/v1/auth/oidc/callback", post(handlers::auth_oidc_callback))
        .route("/api/v1/devices/enroll", post(handlers::devices_enroll))
        .route("/api/v1/policies", post(handlers::policies_create))
        .route("/api/v1/connectors/register", post(handlers::connectors_register))
        .route("/api/v1/decisions/evaluate", post(handlers::decisions_evaluate))
        .layer(
            ServiceBuilder::new()
                .layer(TraceLayer::new_for_http())
                .layer(CorsLayer::permissive())
                // Add rate limiting here if needed
        )
        .with_state(AppState { db_pool, config });

    // Start the server
    let addr = SocketAddr::from(([0, 0, 0, 0], config.bind_port));
    tracing::info!("Starting server on {}", addr);
    axum::Server::bind(&addr)
        .serve(app.into_make_service())
        .await?;

    Ok(())
}

#[derive(Clone)]
pub struct AppState {
    pub db_pool: sqlx::PgPool,
    pub config: config::Config,
}