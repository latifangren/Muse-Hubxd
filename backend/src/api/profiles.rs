use axum::{
    Json, Router,
    extract::{Path, State},
    http::StatusCode,
    routing::{get, post, put},
};
use serde::Deserialize;

use super::ApiError;
use crate::{AppState, profiles as domain};

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/profiles/chrome", get(chrome_info))
        .route("/profiles/discover", get(discover_chrome_profiles))
        .route("/profiles/import", post(import_existing_profile))
        .route("/profiles", get(list_profiles).post(create_profile))
        .route("/profiles/{id}", put(update_profile))
        .route("/profiles/{id}/launch", post(launch_profile))
        .route("/profiles/{id}/open", post(open_profile_surface))
}

#[derive(Deserialize)]
struct NewProfile {
    name: String,
    #[serde(default)]
    purpose: String,
}

async fn list_profiles(
    State(state): State<AppState>,
) -> Result<Json<Vec<domain::Profile>>, ApiError> {
    Ok(Json(domain::list(&state.db).await?))
}

async fn create_profile(
    State(state): State<AppState>,
    Json(input): Json<NewProfile>,
) -> Result<(StatusCode, Json<domain::Profile>), ApiError> {
    let profile = domain::create(
        &state.db,
        domain::NewProfile {
            name: input.name,
            purpose: input.purpose,
        },
    )
    .await?;
    Ok((StatusCode::CREATED, Json(profile)))
}

#[derive(Deserialize)]
struct ProfileUpdate {
    name: String,
    #[serde(default)]
    purpose: String,
}

async fn update_profile(
    State(state): State<AppState>,
    Path(id): Path<i64>,
    Json(input): Json<ProfileUpdate>,
) -> Result<Json<domain::Profile>, ApiError> {
    Ok(Json(
        domain::update(
            &state.db,
            id,
            domain::ProfileUpdate {
                name: input.name,
                purpose: input.purpose,
            },
        )
        .await?,
    ))
}

async fn chrome_info() -> Json<domain::ChromeInfo> {
    Json(domain::chrome_info())
}

async fn discover_chrome_profiles() -> Result<Json<Vec<domain::ExistingChromeProfile>>, ApiError> {
    Ok(Json(domain::discover_existing_profiles()?))
}

#[derive(Deserialize)]
struct ImportExistingProfile {
    name: String,
    #[serde(default)]
    purpose: String,
    chrome_profile_directory: String,
}

async fn import_existing_profile(
    State(state): State<AppState>,
    Json(input): Json<ImportExistingProfile>,
) -> Result<(StatusCode, Json<domain::Profile>), ApiError> {
    let profile = domain::import_existing(
        &state.db,
        domain::ImportExistingProfile {
            name: input.name,
            purpose: input.purpose,
            chrome_profile_directory: input.chrome_profile_directory,
        },
    )
    .await?;
    Ok((StatusCode::CREATED, Json(profile)))
}

async fn launch_profile(
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Result<Json<domain::Profile>, ApiError> {
    Ok(Json(domain::launch(&state.db, id).await?))
}

#[derive(Deserialize)]
struct OpenSurfaceRequest {
    url: String,
}

async fn open_profile_surface(
    State(state): State<AppState>,
    Path(id): Path<i64>,
    Json(input): Json<OpenSurfaceRequest>,
) -> Result<Json<domain::Profile>, ApiError> {
    super::validation::validate_web_url(&input.url)?;
    Ok(Json(
        domain::open_surface(&state.db, id, input.url.trim()).await?,
    ))
}
