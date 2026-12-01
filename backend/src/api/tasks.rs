use axum::{
    Json, Router,
    extract::{Path, State},
    http::StatusCode,
    routing::{get, patch, put},
};
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, Sqlite, Transaction};

use super::ApiError;
use crate::AppState;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/tasks", get(list_tasks).post(create_task))
        .route("/tasks/{id}", put(update_task))
        .route("/tasks/{id}/status", patch(update_task_status))
        .route("/tasks/{id}/activity", get(list_task_activity))
}

#[derive(Debug, Serialize, FromRow)]
struct Task {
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
struct NewTask {
    title: String,
    profile_id: Option<i64>,
    #[serde(default)]
    target_surface_url: String,
    #[serde(default)]
    notes: String,
}

async fn list_tasks(State(state): State<AppState>) -> Result<Json<Vec<Task>>, ApiError> {
    let rows = sqlx::query_as::<_, Task>("SELECT * FROM tasks ORDER BY created_at DESC, id DESC")
        .fetch_all(&state.db)
        .await?;
    Ok(Json(rows))
}

async fn create_task(
    State(state): State<AppState>,
    Json(input): Json<NewTask>,
) -> Result<(StatusCode, Json<Task>), ApiError> {
    let title = input.title.trim();
    if title.is_empty() {
        return Err(ApiError::BadRequest("title is required"));
    }
    super::validation::validate_web_url(&input.target_surface_url)?;
    let mut tx = state.db.begin().await?;
    let task = sqlx::query_as::<_, Task>(
        "INSERT INTO tasks (title, profile_id, target_surface_url, notes) VALUES (?, ?, ?, ?) RETURNING *",
    ).bind(title).bind(input.profile_id).bind(input.target_surface_url.trim()).bind(input.notes.trim()).fetch_one(&mut *tx).await?;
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
struct TaskUpdate {
    title: String,
    profile_id: Option<i64>,
    target_surface_url: String,
    notes: String,
    artifact_url: String,
}

async fn update_task(
    State(state): State<AppState>,
    Path(id): Path<i64>,
    Json(input): Json<TaskUpdate>,
) -> Result<Json<Task>, ApiError> {
    let title = input.title.trim();
    if title.is_empty() {
        return Err(ApiError::BadRequest("title is required"));
    }
    super::validation::validate_web_url(&input.target_surface_url)?;
    super::validation::validate_web_url(&input.artifact_url)?;
    let mut tx = state.db.begin().await?;
    let old = sqlx::query_as::<_, Task>("SELECT * FROM tasks WHERE id = ?")
        .bind(id)
        .fetch_optional(&mut *tx)
        .await?
        .ok_or(ApiError::NotFound)?;
    let task = sqlx::query_as::<_, Task>(
        "UPDATE tasks SET title = ?, profile_id = ?, target_surface_url = ?, notes = ?, artifact_url = ?, updated_at = CURRENT_TIMESTAMP WHERE id = ? RETURNING *",
    ).bind(title).bind(input.profile_id).bind(input.target_surface_url.trim()).bind(input.notes.trim()).bind(input.artifact_url.trim()).bind(id).fetch_one(&mut *tx).await?;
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
struct TaskStatusUpdate {
    status: String,
    #[serde(default = "manual_source")]
    status_source: String,
    #[serde(default)]
    details: String,
}

fn manual_source() -> String {
    "manual".to_owned()
}

async fn update_task_status(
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
    ).bind(&input.status).bind(&input.status_source).bind(id).fetch_one(&mut *tx).await?;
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
struct TaskActivity {
    id: i64,
    task_id: i64,
    activity_type: String,
    from_status: Option<String>,
    to_status: Option<String>,
    source: String,
    details: String,
    created_at: String,
}

async fn list_task_activity(
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Result<Json<Vec<TaskActivity>>, ApiError> {
    let rows = sqlx::query_as::<_, TaskActivity>("SELECT task_activity.* FROM task_activity JOIN tasks ON tasks.id = task_activity.task_id WHERE task_id = ? ORDER BY task_activity.created_at, task_activity.id").bind(id).fetch_all(&state.db).await?;
    Ok(Json(rows))
}

pub(super) async fn record_activity(
    tx: &mut Transaction<'_, Sqlite>,
    task_id: i64,
    activity_type: &str,
    from_status: Option<&str>,
    to_status: Option<&str>,
    source: &str,
    details: &str,
) -> Result<(), ApiError> {
    sqlx::query("INSERT INTO task_activity (task_id, activity_type, from_status, to_status, source, details) VALUES (?, ?, ?, ?, ?, ?)")
        .bind(task_id).bind(activity_type).bind(from_status).bind(to_status).bind(source).bind(details).execute(&mut **tx).await?;
    Ok(())
}
