use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
    response::IntoResponse,
};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;

use crate::AppState;

#[derive(Serialize)]
pub struct HealthResponse {
    status: &'static str,
}

pub async fn health() -> Json<HealthResponse> {
    Json(HealthResponse { status: "ok" })
}

#[derive(Deserialize)]
pub struct NewProfile {
    name: String,
    #[serde(default)]
    purpose: String,
}

pub async fn list_profiles(
    State(state): State<AppState>,
) -> Result<Json<Vec<crate::profiles::Profile>>, ApiError> {
    Ok(Json(crate::profiles::list(&state.db).await?))
}

pub async fn create_profile(
    State(state): State<AppState>,
    Json(input): Json<NewProfile>,
) -> Result<(StatusCode, Json<crate::profiles::Profile>), ApiError> {
    let profile = crate::profiles::create(
        &state.db,
        crate::profiles::NewProfile {
            name: input.name,
            purpose: input.purpose,
        },
    )
    .await?;
    Ok((StatusCode::CREATED, Json(profile)))
}

#[derive(Deserialize)]
pub struct ProfileUpdate {
    name: String,
    #[serde(default)]
    purpose: String,
}

pub async fn update_profile(
    State(state): State<AppState>,
    Path(id): Path<i64>,
    Json(input): Json<ProfileUpdate>,
) -> Result<Json<crate::profiles::Profile>, ApiError> {
    Ok(Json(
        crate::profiles::update(
            &state.db,
            id,
            crate::profiles::ProfileUpdate {
                name: input.name,
                purpose: input.purpose,
            },
        )
        .await?,
    ))
}

pub async fn chrome_info() -> Json<crate::profiles::ChromeInfo> {
    Json(crate::profiles::chrome_info())
}

pub async fn launch_profile(
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Result<Json<crate::profiles::Profile>, ApiError> {
    Ok(Json(crate::profiles::launch(&state.db, id).await?))
}

#[derive(Debug, Serialize, FromRow)]
pub struct Task {
    id: i64,
    title: String,
    profile_id: Option<i64>,
    target_surface_url: String,
    status: String,
    status_source: String,
    notes: String,
    artifact_url: String,
    created_at: String,
    updated_at: String,
}

#[derive(Deserialize)]
pub struct NewTask {
    title: String,
    profile_id: Option<i64>,
    #[serde(default)]
    target_surface_url: String,
    #[serde(default)]
    notes: String,
}

pub async fn list_tasks(State(state): State<AppState>) -> Result<Json<Vec<Task>>, ApiError> {
    let rows = sqlx::query_as::<_, Task>("SELECT * FROM tasks ORDER BY created_at DESC, id DESC")
        .fetch_all(&state.db)
        .await?;
    Ok(Json(rows))
}

pub async fn create_task(
    State(state): State<AppState>,
    Json(input): Json<NewTask>,
) -> Result<(StatusCode, Json<Task>), ApiError> {
    let title = input.title.trim();
    if title.is_empty() {
        return Err(ApiError::BadRequest("title is required"));
    }
    let row = sqlx::query_as::<_, Task>(
        "INSERT INTO tasks (title, profile_id, target_surface_url, notes) VALUES (?, ?, ?, ?) RETURNING *",
    ).bind(title).bind(input.profile_id).bind(input.target_surface_url.trim())
        .bind(input.notes.trim()).fetch_one(&state.db).await?;
    Ok((StatusCode::CREATED, Json(row)))
}

#[derive(Deserialize)]
pub struct TaskStatusUpdate {
    status: String,
    #[serde(default = "manual_source")]
    status_source: String,
}

fn manual_source() -> String {
    "manual".to_owned()
}

pub async fn update_task_status(
    State(state): State<AppState>,
    Path(id): Path<i64>,
    Json(input): Json<TaskStatusUpdate>,
) -> Result<Json<Task>, ApiError> {
    const STATUSES: [&str; 6] = [
        "planned",
        "in_progress",
        "awaiting_review",
        "done",
        "failed",
        "cancelled",
    ];
    const SOURCES: [&str; 3] = ["manual", "agent_reported", "observed"];
    if !STATUSES.contains(&input.status.as_str())
        || !SOURCES.contains(&input.status_source.as_str())
    {
        return Err(ApiError::BadRequest("invalid task status or status_source"));
    }
    let row = sqlx::query_as::<_, Task>(
        "UPDATE tasks SET status = ?, status_source = ?, updated_at = CURRENT_TIMESTAMP WHERE id = ? RETURNING *",
    ).bind(input.status).bind(input.status_source).bind(id).fetch_optional(&state.db).await?
        .ok_or(ApiError::NotFound)?;
    Ok(Json(row))
}

#[derive(Debug, Serialize, FromRow)]
pub struct Review {
    id: i64,
    task_id: i64,
    action_type: String,
    payload_preview: String,
    status: String,
    reviewer_notes: String,
    reviewed_at: Option<String>,
    created_at: String,
}

#[derive(Deserialize)]
pub struct NewReview {
    task_id: i64,
    action_type: String,
    #[serde(default)]
    payload_preview: String,
}

pub async fn list_reviews(State(state): State<AppState>) -> Result<Json<Vec<Review>>, ApiError> {
    let rows =
        sqlx::query_as::<_, Review>("SELECT * FROM reviews ORDER BY created_at DESC, id DESC")
            .fetch_all(&state.db)
            .await?;
    Ok(Json(rows))
}

pub async fn create_review(
    State(state): State<AppState>,
    Json(input): Json<NewReview>,
) -> Result<(StatusCode, Json<Review>), ApiError> {
    if input.action_type.trim().is_empty() {
        return Err(ApiError::BadRequest("action_type is required"));
    }
    let row = sqlx::query_as::<_, Review>(
        "INSERT INTO reviews (task_id, action_type, payload_preview) VALUES (?, ?, ?) RETURNING *",
    )
    .bind(input.task_id)
    .bind(input.action_type.trim())
    .bind(input.payload_preview.trim())
    .fetch_one(&state.db)
    .await?;
    Ok((StatusCode::CREATED, Json(row)))
}

#[derive(Deserialize)]
pub struct ReviewDecision {
    status: String,
    #[serde(default)]
    reviewer_notes: String,
}

pub async fn decide_review(
    State(state): State<AppState>,
    Path(id): Path<i64>,
    Json(input): Json<ReviewDecision>,
) -> Result<Json<Review>, ApiError> {
    if !["approved", "rejected"].contains(&input.status.as_str()) {
        return Err(ApiError::BadRequest(
            "review status must be approved or rejected",
        ));
    }
    let row = sqlx::query_as::<_, Review>(
        "UPDATE reviews SET status = ?, reviewer_notes = ?, reviewed_at = CURRENT_TIMESTAMP WHERE id = ? RETURNING *",
    ).bind(input.status).bind(input.reviewer_notes.trim()).bind(id).fetch_optional(&state.db).await?
        .ok_or(ApiError::NotFound)?;
    Ok(Json(row))
}

pub enum ApiError {
    BadRequest(&'static str),
    NotFound,
    ServiceUnavailable(&'static str),
    Internal(Box<dyn std::error::Error + Send + Sync>),
    Database(sqlx::Error),
}

impl From<sqlx::Error> for ApiError {
    fn from(error: sqlx::Error) -> Self {
        Self::Database(error)
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> axum::response::Response {
        let (status, message) = match self {
            Self::BadRequest(message) => (StatusCode::BAD_REQUEST, message.to_owned()),
            Self::NotFound => (StatusCode::NOT_FOUND, "record not found".to_owned()),
            Self::ServiceUnavailable(message) => {
                (StatusCode::SERVICE_UNAVAILABLE, message.to_owned())
            }
            Self::Internal(error) => {
                tracing::error!(%error, "profile operation failed");
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "profile operation failed".to_owned(),
                )
            }
            Self::Database(sqlx::Error::Database(error)) if error.is_unique_violation() => (
                StatusCode::CONFLICT,
                "a record with this unique value already exists".to_owned(),
            ),
            Self::Database(error) => {
                tracing::error!(%error, "database request failed");
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "database request failed".to_owned(),
                )
            }
        };
        (status, message).into_response()
    }
}
