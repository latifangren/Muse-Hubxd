mod api;
mod profiles;
mod storage;

use std::{env, net::SocketAddr};

use axum::{Router, routing::get};
use tower_http::services::ServeDir;
use tracing_subscriber::EnvFilter;

#[derive(Clone)]
pub struct AppState {
    pub db: sqlx::SqlitePool,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .init();

    let db = storage::open_database().await?;
    let state = AppState { db };
    let api = Router::new()
        .route("/health", get(api::health))
        .route("/profiles/chrome", get(api::chrome_info))
        .route("/profiles/discover", get(api::discover_chrome_profiles))
        .route(
            "/profiles/import",
            axum::routing::post(api::import_existing_profile),
        )
        .route(
            "/profiles",
            get(api::list_profiles).post(api::create_profile),
        )
        .route("/profiles/{id}", axum::routing::put(api::update_profile))
        .route(
            "/profiles/{id}/launch",
            axum::routing::post(api::launch_profile),
        )
        .route(
            "/profiles/{id}/open",
            axum::routing::post(api::open_profile_surface),
        )
        .route("/tasks", get(api::list_tasks).post(api::create_task))
        .route("/tasks/{id}", axum::routing::put(api::update_task))
        .route(
            "/tasks/{id}/status",
            axum::routing::patch(api::update_task_status),
        )
        .route("/tasks/{id}/activity", get(api::list_task_activity))
        .route("/reviews", get(api::list_reviews).post(api::create_review))
        .route("/reviews/{id}", axum::routing::patch(api::decide_review))
        .with_state(state);

    let app = Router::new()
        .nest("/api", api)
        .fallback_service(ServeDir::new("frontend/dist").append_index_html_on_directories(true));

    let address: SocketAddr = env::var("MUSE_HUB_BIND")
        .unwrap_or_else(|_| "127.0.0.1:38741".to_owned())
        .parse()?;
    let listener = tokio::net::TcpListener::bind(address).await?;
    tracing::info!(%address, "Muse Hub server started");
    axum::serve(listener, app).await?;
    Ok(())
}
