use axum::{http::StatusCode, response::IntoResponse};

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
