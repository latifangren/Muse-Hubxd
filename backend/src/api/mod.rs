mod profiles;
mod reviews;
mod tasks;
mod validation;

use axum::{Json, Router, routing::get};
use serde::Serialize;

use crate::AppState;
pub use crate::error::ApiError;

pub fn router(state: AppState) -> Router {
    Router::new()
        .route("/health", get(health))
        .merge(profiles::router())
        .merge(tasks::router())
        .merge(reviews::router())
        .with_state(state)
}

#[derive(Serialize)]
struct HealthResponse {
    status: &'static str,
}

async fn health() -> Json<HealthResponse> {
    Json(HealthResponse { status: "ok" })
}
