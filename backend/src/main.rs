mod api;
mod error;
mod profiles;
mod storage;

use std::{env, net::SocketAddr};

use axum::Router;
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
    let api = api::router(state);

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
