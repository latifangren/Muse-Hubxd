use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
    response::IntoResponse,
};
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, Sqlite, Transaction};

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

pub async fn discover_chrome_profiles()
-> Result<Json<Vec<crate::profiles::ExistingChromeProfile>>, ApiError> {
    Ok(Json(crate::profiles::discover_existing_profiles()?))
}

#[derive(Deserialize)]
pub struct ImportExistingProfile {
    name: String,
    #[serde(default)]
    purpose: String,
    chrome_profile_directory: String,
}

pub async fn import_existing_profile(
    State(state): State<AppState>,
    Json(input): Json<ImportExistingProfile>,
) -> Result<(StatusCode, Json<crate::profiles::Profile>), ApiError> {
    let profile = crate::profiles::import_existing(
        &state.db,
        crate::profiles::ImportExistingProfile {
            name: input.name,
            purpose: input.purpose,
            chrome_profile_directory: input.chrome_profile_directory,
        },
    )
    .await?;
    Ok((StatusCode::CREATED, Json(profile)))
}

pub async fn launch_profile(
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Result<Json<crate::profiles::Profile>, ApiError> {
    Ok(Json(crate::profiles::launch(&state.db, id).await?))
}

#[derive(Deserialize)]
pub struct OpenSurfaceRequest {
    url: String,
}

pub async fn open_profile_surface(
    State(state): State<AppState>,
    Path(id): Path<i64>,
    Json(input): Json<OpenSurfaceRequest>,
) -> Result<Json<crate::profiles::Profile>, ApiError> {
    validate_optional_web_url(&input.url)?;
    Ok(Json(
        crate::profiles::open_surface(&state.db, id, input.url.trim()).await?,
    ))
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

fn validate_optional_web_url(value: &str) -> Result<(), ApiError> {
    let value = value.trim();
    if value.len() > 2048 {
        return Err(ApiError::BadRequest(
            "URLs must be 2048 characters or fewer",
        ));
    }
    if !value.is_empty()
        && !value.to_ascii_lowercase().starts_with("https://")
        && !value.to_ascii_lowercase().starts_with("http://")
    {
        return Err(ApiError::BadRequest("URLs must use http or https"));
    }
    Ok(())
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
    validate_optional_web_url(&input.target_surface_url)?;
    let mut tx = state.db.begin().await?;
    let task = sqlx::query_as::<_, Task>(
        "INSERT INTO tasks (title, profile_id, target_surface_url, notes) VALUES (?, ?, ?, ?) RETURNING *",
    )
    .bind(title)
    .bind(input.profile_id)
    .bind(input.target_surface_url.trim())
    .bind(input.notes.trim())
    .fetch_one(&mut *tx)
    .await?;
    record_activity(
        &mut tx,
        task.id,
        "task_created",
        None,
        Some(&task.status),
        "manual",
        "Task added to queue",
    )
    .await?;
    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(task)))
}

#[derive(Deserialize)]
pub struct TaskUpdate {
    title: String,
    profile_id: Option<i64>,
    target_surface_url: String,
    notes: String,
    artifact_url: String,
}

pub async fn update_task(
    State(state): State<AppState>,
    Path(id): Path<i64>,
    Json(input): Json<TaskUpdate>,
) -> Result<Json<Task>, ApiError> {
    let title = input.title.trim();
    if title.is_empty() {
        return Err(ApiError::BadRequest("title is required"));
    }
    validate_optional_web_url(&input.target_surface_url)?;
    validate_optional_web_url(&input.artifact_url)?;
    let mut tx = state.db.begin().await?;
    let old = sqlx::query_as::<_, Task>("SELECT * FROM tasks WHERE id = ?")
        .bind(id)
        .fetch_optional(&mut *tx)
        .await?
        .ok_or(ApiError::NotFound)?;
    let task = sqlx::query_as::<_, Task>(
        "UPDATE tasks SET title = ?, profile_id = ?, target_surface_url = ?, notes = ?, artifact_url = ?, updated_at = CURRENT_TIMESTAMP WHERE id = ? RETURNING *",
    )
    .bind(title)
    .bind(input.profile_id)
    .bind(input.target_surface_url.trim())
    .bind(input.notes.trim())
    .bind(input.artifact_url.trim())
    .bind(id)
    .fetch_one(&mut *tx)
    .await?;
    if old.title != task.title
        || old.profile_id != task.profile_id
        || old.target_surface_url != task.target_surface_url
        || old.notes != task.notes
        || old.artifact_url != task.artifact_url
    {
        record_activity(
            &mut tx,
            id,
            "task_details_updated",
            Some(&old.status),
            Some(&task.status),
            "manual",
            "Task details updated",
        )
        .await?;
    }
    tx.commit().await?;
    Ok(Json(task))
}

#[derive(Deserialize)]
pub struct TaskStatusUpdate {
    status: String,
    #[serde(default = "manual_source")]
    status_source: String,
    #[serde(default)]
    details: String,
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
    if input.status == "awaiting_review" {
        return Err(ApiError::BadRequest(
            "create a review request to move a task into review",
        ));
    }

    let mut tx = state.db.begin().await?;
    let old = sqlx::query_as::<_, Task>("SELECT * FROM tasks WHERE id = ?")
        .bind(id)
        .fetch_optional(&mut *tx)
        .await?
        .ok_or(ApiError::NotFound)?;
    if input.status == "done" {
        let pending: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM reviews WHERE task_id = ? AND status = 'pending'",
        )
        .bind(id)
        .fetch_one(&mut *tx)
        .await?;
        if pending > 0 {
            return Err(ApiError::Conflict(
                "resolve the pending review before marking this task done",
            ));
        }
    }
    let task = sqlx::query_as::<_, Task>(
        "UPDATE tasks SET status = ?, status_source = ?, updated_at = CURRENT_TIMESTAMP WHERE id = ? RETURNING *",
    )
    .bind(&input.status)
    .bind(&input.status_source)
    .bind(id)
    .fetch_one(&mut *tx)
    .await?;
    if old.status != task.status || old.status_source != task.status_source {
        record_activity(
            &mut tx,
            id,
            "status_changed",
            Some(&old.status),
            Some(&task.status),
            &task.status_source,
            input.details.trim(),
        )
        .await?;
    }
    tx.commit().await?;
    Ok(Json(task))
}

#[derive(Debug, Serialize, FromRow)]
pub struct TaskActivity {
    id: i64,
    task_id: i64,
    activity_type: String,
    from_status: Option<String>,
    to_status: Option<String>,
    source: String,
    details: String,
    created_at: String,
}

pub async fn list_task_activity(
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Result<Json<Vec<TaskActivity>>, ApiError> {
    let rows = sqlx::query_as::<_, TaskActivity>(
        "SELECT task_activity.* FROM task_activity JOIN tasks ON tasks.id = task_activity.task_id WHERE task_id = ? ORDER BY task_activity.created_at, task_activity.id",
    )
    .bind(id)
    .fetch_all(&state.db)
    .await?;
    Ok(Json(rows))
}

async fn record_activity(
    tx: &mut Transaction<'_, Sqlite>,
    task_id: i64,
    activity_type: &str,
    from_status: Option<&str>,
    to_status: Option<&str>,
    source: &str,
    details: &str,
) -> Result<(), ApiError> {
    sqlx::query(
        "INSERT INTO task_activity (task_id, activity_type, from_status, to_status, source, details) VALUES (?, ?, ?, ?, ?, ?)",
    )
    .bind(task_id)
    .bind(activity_type)
    .bind(from_status)
    .bind(to_status)
    .bind(source)
    .bind(details)
    .execute(&mut **tx)
    .await?;
    Ok(())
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
    let action_type = input.action_type.trim();
    if action_type.is_empty() {
        return Err(ApiError::BadRequest("action_type is required"));
    }
    let mut tx = state.db.begin().await?;
    let task = sqlx::query_as::<_, Task>("SELECT * FROM tasks WHERE id = ?")
        .bind(input.task_id)
        .fetch_optional(&mut *tx)
        .await?
        .ok_or(ApiError::NotFound)?;
    if ["done", "failed", "cancelled"].contains(&task.status.as_str()) {
        return Err(ApiError::Conflict(
            "reopen the task before requesting another review",
        ));
    }
    let review = sqlx::query_as::<_, Review>(
        "INSERT INTO reviews (task_id, action_type, payload_preview) VALUES (?, ?, ?) RETURNING *",
    )
    .bind(input.task_id)
    .bind(action_type)
    .bind(input.payload_preview.trim())
    .fetch_one(&mut *tx)
    .await?;
    let updated = sqlx::query_as::<_, Task>(
        "UPDATE tasks SET status = 'awaiting_review', status_source = 'manual', updated_at = CURRENT_TIMESTAMP WHERE id = ? RETURNING *",
    )
    .bind(input.task_id)
    .fetch_one(&mut *tx)
    .await?;
    record_activity(
        &mut tx,
        input.task_id,
        "review_requested",
        Some(&task.status),
        Some(&updated.status),
        "manual",
        action_type,
    )
    .await?;
    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(review)))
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
    let mut tx = state.db.begin().await?;
    let review = sqlx::query_as::<_, Review>("SELECT * FROM reviews WHERE id = ?")
        .bind(id)
        .fetch_optional(&mut *tx)
        .await?
        .ok_or(ApiError::NotFound)?;
    if review.status != "pending" {
        return Err(ApiError::Conflict("this review has already been decided"));
    }
    let updated_review = sqlx::query_as::<_, Review>(
        "UPDATE reviews SET status = ?, reviewer_notes = ?, reviewed_at = CURRENT_TIMESTAMP WHERE id = ? RETURNING *",
    )
    .bind(&input.status)
    .bind(input.reviewer_notes.trim())
    .bind(id)
    .fetch_one(&mut *tx)
    .await?;
    let old_task = sqlx::query_as::<_, Task>("SELECT * FROM tasks WHERE id = ?")
        .bind(review.task_id)
        .fetch_one(&mut *tx)
        .await?;
    let task = sqlx::query_as::<_, Task>(
        "UPDATE tasks SET status = CASE WHEN status = 'awaiting_review' THEN 'in_progress' ELSE status END, status_source = 'manual', updated_at = CURRENT_TIMESTAMP WHERE id = ? RETURNING *",
    )
    .bind(review.task_id)
    .fetch_one(&mut *tx)
    .await?;
    record_activity(
        &mut tx,
        review.task_id,
        if input.status == "approved" {
            "review_approved"
        } else {
            "review_rejected"
        },
        Some(&old_task.status),
        Some(&task.status),
        "manual",
        input.reviewer_notes.trim(),
    )
    .await?;
    tx.commit().await?;
    Ok(Json(updated_review))
}

pub enum ApiError {
    BadRequest(&'static str),
    Conflict(&'static str),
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
            Self::Conflict(message) => (StatusCode::CONFLICT, message.to_owned()),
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
