use axum::{
    Json, Router,
    extract::{Path, State},
    http::StatusCode,
    routing::{get, patch},
};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;

use super::ApiError;
use crate::AppState;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/reviews", get(list_reviews).post(create_review))
        .route("/reviews/{id}", patch(decide_review))
}

#[derive(Debug, Serialize, FromRow)]
struct Review {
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
struct NewReview {
    task_id: i64,
    action_type: String,
    #[serde(default)]
    payload_preview: String,
}

#[derive(FromRow)]
struct Task {
    status: String,
}

async fn list_reviews(State(state): State<AppState>) -> Result<Json<Vec<Review>>, ApiError> {
    let rows =
        sqlx::query_as::<_, Review>("SELECT * FROM reviews ORDER BY created_at DESC, id DESC")
            .fetch_all(&state.db)
            .await?;
    Ok(Json(rows))
}

async fn create_review(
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
    let updated = sqlx::query_as::<_, Task>("UPDATE tasks SET status = 'awaiting_review', status_source = 'manual', updated_at = CURRENT_TIMESTAMP WHERE id = ? RETURNING *")
        .bind(input.task_id).fetch_one(&mut *tx).await?;
    super::tasks::record_activity(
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
struct ReviewDecision {
    status: String,
    #[serde(default)]
    reviewer_notes: String,
}

async fn decide_review(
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
    let updated_review = sqlx::query_as::<_, Review>("UPDATE reviews SET status = ?, reviewer_notes = ?, reviewed_at = CURRENT_TIMESTAMP WHERE id = ? RETURNING *")
        .bind(&input.status).bind(input.reviewer_notes.trim()).bind(id).fetch_one(&mut *tx).await?;
    let old_task = sqlx::query_as::<_, Task>("SELECT * FROM tasks WHERE id = ?")
        .bind(review.task_id)
        .fetch_one(&mut *tx)
        .await?;
    let task = sqlx::query_as::<_, Task>("UPDATE tasks SET status = CASE WHEN status = 'awaiting_review' THEN 'in_progress' ELSE status END, status_source = 'manual', updated_at = CURRENT_TIMESTAMP WHERE id = ? RETURNING *")
        .bind(review.task_id).fetch_one(&mut *tx).await?;
    let activity_type = if input.status == "approved" {
        "review_approved"
    } else {
        "review_rejected"
    };
    super::tasks::record_activity(
        &mut tx,
        review.task_id,
        activity_type,
        Some(&old_task.status),
        Some(&task.status),
        "manual",
        input.reviewer_notes.trim(),
    )
    .await?;
    tx.commit().await?;
    Ok(Json(updated_review))
}
