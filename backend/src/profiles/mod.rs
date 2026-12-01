mod chrome;
mod process;

pub use chrome::{ChromeInfo, ExistingChromeProfile};

use serde::Serialize;
use sqlx::FromRow;
use std::{
    path::{Path, PathBuf},
    process::Command,
};
use sysinfo::{Pid, ProcessRefreshKind, ProcessesToUpdate, System, UpdateKind};
use uuid::Uuid;

use crate::{error::ApiError, storage};

#[derive(Debug, Serialize)]
pub struct Profile {
    pub id: i64,
    pub name: String,
    pub data_dir_path: String,
    pub purpose: String,
    pub required_extensions: String,
    pub last_known_pid: Option<i64>,
    pub is_running: bool,
    pub process_status: String,
    pub storage_kind: String,
    pub chrome_profile_directory: String,
    pub user_data_root_path: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(FromRow)]
struct ProfileRow {
    id: i64,
    name: String,
    data_dir_path: String,
    purpose: String,
    required_extensions: String,
    last_known_pid: Option<i64>,
    storage_kind: String,
    chrome_profile_directory: String,
    user_data_root_path: Option<String>,
    created_at: String,
    updated_at: String,
}

impl ProfileRow {
    fn into_view(self, is_running: bool, process_status: &str) -> Profile {
        Profile {
            id: self.id,
            name: self.name,
            data_dir_path: self.data_dir_path,
            purpose: self.purpose,
            required_extensions: self.required_extensions,
            last_known_pid: if is_running {
                self.last_known_pid
            } else {
                None
            },
            is_running,
            process_status: process_status.to_owned(),
            storage_kind: self.storage_kind,
            chrome_profile_directory: self.chrome_profile_directory,
            user_data_root_path: self.user_data_root_path,
            created_at: self.created_at,
            updated_at: self.updated_at,
        }
    }
}

pub struct ImportExistingProfile {
    pub name: String,
    pub purpose: String,
    pub chrome_profile_directory: String,
}
pub struct NewProfile {
    pub name: String,
    pub purpose: String,
}
pub struct ProfileUpdate {
    pub name: String,
    pub purpose: String,
}

pub async fn list(db: &sqlx::SqlitePool) -> Result<Vec<Profile>, ApiError> {
    let rows = sqlx::query_as::<_, ProfileRow>("SELECT * FROM profiles ORDER BY name")
        .fetch_all(db)
        .await?;
    let mut system = System::new();
    system.refresh_processes_specifics(
        ProcessesToUpdate::All,
        true,
        ProcessRefreshKind::nothing().with_cmd(UpdateKind::Always),
    );
    Ok(rows
        .into_iter()
        .map(|row| {
            let is_running = process::row_matches_process(&system, &row);
            let status = process::profile_process_status(&row, is_running);
            row.into_view(is_running, status)
        })
        .collect())
}

pub async fn create(db: &sqlx::SqlitePool, input: NewProfile) -> Result<Profile, ApiError> {
    let name = input.name.trim();
    if name.is_empty() {
        return Err(ApiError::BadRequest("name is required"));
    }
    let directory = storage::profiles_directory().map_err(ApiError::Internal)?;
    std::fs::create_dir_all(&directory).map_err(|error| ApiError::Internal(error.into()))?;
    let profile_dir = directory.join(Uuid::new_v4().to_string());
    std::fs::create_dir(&profile_dir).map_err(|error| ApiError::Internal(error.into()))?;
    let canonical_dir = profile_dir
        .canonicalize()
        .map_err(|error| ApiError::Internal(error.into()))?;
    let row = match sqlx::query_as::<_, ProfileRow>(
        "INSERT INTO profiles (name, data_dir_path, purpose) VALUES (?, ?, ?) RETURNING *",
    )
    .bind(name)
    .bind(canonical_dir.to_string_lossy().as_ref())
    .bind(input.purpose.trim())
    .fetch_one(db)
    .await
    {
        Ok(row) => row,
        Err(error) => {
            let _ = std::fs::remove_dir(&canonical_dir);
            return Err(error.into());
        }
    };
    Ok(row.into_view(false, "closed"))
}

pub async fn import_existing(
    db: &sqlx::SqlitePool,
    input: ImportExistingProfile,
) -> Result<Profile, ApiError> {
    let name = input.name.trim();
    if name.is_empty() {
        return Err(ApiError::BadRequest("name is required"));
    }
    let directory = input.chrome_profile_directory.trim();
    let candidate = chrome::discover_existing_profiles()?
        .into_iter()
        .find(|candidate| candidate.directory == directory)
        .ok_or(ApiError::BadRequest(
            "the selected Chrome profile is no longer available",
        ))?;
    let root = Path::new(&candidate.user_data_root_path)
        .canonicalize()
        .map_err(|error| ApiError::Internal(error.into()))?;
    let profile_directory = root.join(directory);
    let canonical_profile_directory = profile_directory
        .canonicalize()
        .map_err(|error| ApiError::Internal(error.into()))?;
    if canonical_profile_directory.parent() != Some(root.as_path())
        || !canonical_profile_directory.is_dir()
    {
        return Err(ApiError::BadRequest(
            "the selected Chrome profile folder is invalid",
        ));
    }
    let root_text = root.to_string_lossy().into_owned();
    let profile_text = canonical_profile_directory.to_string_lossy().into_owned();
    if sqlx::query_scalar::<_, i64>("SELECT id FROM profiles WHERE storage_kind = 'existing' AND user_data_root_path = ? AND chrome_profile_directory = ?")
        .bind(&root_text).bind(directory).fetch_optional(db).await?.is_some() {
        return Err(ApiError::BadRequest("this Chrome profile is already in Muse Hub"));
    }
    let row = sqlx::query_as::<_, ProfileRow>("INSERT INTO profiles (name, data_dir_path, purpose, storage_kind, chrome_profile_directory, user_data_root_path) VALUES (?, ?, ?, 'existing', ?, ?) RETURNING *")
        .bind(name).bind(profile_text).bind(input.purpose.trim()).bind(directory).bind(root_text).fetch_one(db).await?;
    Ok(row.into_view(false, "not_tracked"))
}

pub async fn update(
    db: &sqlx::SqlitePool,
    id: i64,
    input: ProfileUpdate,
) -> Result<Profile, ApiError> {
    let name = input.name.trim();
    if name.is_empty() {
        return Err(ApiError::BadRequest("name is required"));
    }
    let row = sqlx::query_as::<_, ProfileRow>("UPDATE profiles SET name = ?, purpose = ?, updated_at = CURRENT_TIMESTAMP WHERE id = ? RETURNING *")
        .bind(name).bind(input.purpose.trim()).bind(id).fetch_optional(db).await?.ok_or(ApiError::NotFound)?;
    let mut system = System::new();
    system.refresh_processes_specifics(
        ProcessesToUpdate::All,
        true,
        ProcessRefreshKind::nothing().with_cmd(UpdateKind::Always),
    );
    let is_running = process::row_matches_process(&system, &row);
    let status = process::profile_process_status(&row, is_running);
    Ok(row.into_view(is_running, status))
}

pub fn chrome_info() -> ChromeInfo {
    chrome::chrome_info()
}
pub fn discover_existing_profiles() -> Result<Vec<ExistingChromeProfile>, ApiError> {
    chrome::discover_existing_profiles()
}

pub async fn launch(db: &sqlx::SqlitePool, id: i64) -> Result<Profile, ApiError> {
    launch_with_url(db, id, None).await
}
pub async fn open_surface(db: &sqlx::SqlitePool, id: i64, url: &str) -> Result<Profile, ApiError> {
    launch_with_url(db, id, Some(url)).await
}

async fn launch_with_url(
    db: &sqlx::SqlitePool,
    id: i64,
    url: Option<&str>,
) -> Result<Profile, ApiError> {
    let row = sqlx::query_as::<_, ProfileRow>("SELECT * FROM profiles WHERE id = ?")
        .bind(id)
        .fetch_optional(db)
        .await?
        .ok_or(ApiError::NotFound)?;
    let (user_data_root, profile_directory) = validate_profile_location(&row)?;
    let mut system = System::new();
    system.refresh_processes_specifics(
        ProcessesToUpdate::All,
        true,
        ProcessRefreshKind::nothing().with_cmd(UpdateKind::Always),
    );
    let is_running = process::row_matches_process(&system, &row);
    let (chrome_path, _) = chrome::resolve_chrome().ok_or(ApiError::ServiceUnavailable(
        "Chrome was not found. Set MUSE_HUB_CHROME_PATH to the browser executable.",
    ))?;
    let mut command = Command::new(chrome_path);
    command
        .arg(format!("--user-data-dir={}", user_data_root.display()))
        .arg("--no-first-run");
    if row.storage_kind == "existing" {
        command.arg(format!("--profile-directory={profile_directory}"));
    }
    if let Some(url) = url {
        command.arg(url);
    } else if is_running || row.storage_kind == "existing" {
        command.arg("--new-window");
    }
    let child = command
        .spawn()
        .map_err(|error| ApiError::Internal(error.into()))?;
    if is_running {
        tokio::task::spawn_blocking(move || {
            let mut child = child;
            let _ = child.wait();
        });
        return Ok(row.into_view(true, "active"));
    }
    let child_pid = child.id();
    let tracked = process::process_matches_profile(
        Pid::from_u32(child_pid),
        &user_data_root,
        &profile_directory,
        row.storage_kind == "existing",
    );
    tokio::task::spawn_blocking(move || {
        let mut child = child;
        let _ = child.wait();
    });
    if row.storage_kind == "existing" && !tracked {
        return Ok(row.into_view(false, "not_tracked"));
    }
    let row = sqlx::query_as::<_, ProfileRow>("UPDATE profiles SET last_known_pid = ?, updated_at = CURRENT_TIMESTAMP WHERE id = ? RETURNING *")
        .bind(i64::from(child_pid)).bind(id).fetch_one(db).await?;
    Ok(row.into_view(true, "active"))
}

fn validate_profile_location(row: &ProfileRow) -> Result<(PathBuf, String), ApiError> {
    if row.storage_kind == "managed" {
        let path = storage::validate_profile_path(Path::new(&row.data_dir_path))
            .map_err(ApiError::Internal)?;
        if !path.is_dir() {
            return Err(ApiError::BadRequest(
                "profile data directory is missing; recreate this profile",
            ));
        }
        return Ok((path, "Default".to_owned()));
    }
    let candidate = chrome::discover_existing_profiles()?
        .into_iter()
        .find(|candidate| {
            candidate.directory == row.chrome_profile_directory
                && Some(candidate.user_data_root_path.as_str())
                    == row.user_data_root_path.as_deref()
        })
        .ok_or(ApiError::BadRequest(
            "the registered Chrome profile is no longer available",
        ))?;
    let root = Path::new(&candidate.user_data_root_path)
        .canonicalize()
        .map_err(|error| ApiError::Internal(error.into()))?;
    let profile_path = root
        .join(&candidate.directory)
        .canonicalize()
        .map_err(|error| ApiError::Internal(error.into()))?;
    let stored_path = Path::new(&row.data_dir_path)
        .canonicalize()
        .map_err(|error| ApiError::Internal(error.into()))?;
    if profile_path != stored_path || profile_path.parent() != Some(root.as_path()) {
        return Err(ApiError::BadRequest(
            "the registered Chrome profile path changed",
        ));
    }
    Ok((root, candidate.directory))
}
