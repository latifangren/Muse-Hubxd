use std::{
    env,
    path::{Path, PathBuf},
    process::Command,
};

use serde::Serialize;
use sqlx::FromRow;
use sysinfo::{Pid, ProcessRefreshKind, ProcessesToUpdate, System, UpdateKind};
use uuid::Uuid;

use crate::{api::ApiError, storage};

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

#[derive(Debug, Serialize)]
pub struct ChromeInfo {
    pub path: Option<String>,
    pub source: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct ExistingChromeProfile {
    pub directory: String,
    pub name: String,
    pub user_data_root_path: String,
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
            let is_running = row_matches_process(&system, &row);
            let status = if is_running {
                "active"
            } else if row.storage_kind == "existing" {
                "not_tracked"
            } else {
                "closed"
            };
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
    let candidate = discover_existing_profiles()?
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
    if sqlx::query_scalar::<_, i64>(
        "SELECT id FROM profiles WHERE storage_kind = 'existing' AND user_data_root_path = ? AND chrome_profile_directory = ?",
    )
    .bind(&root_text)
    .bind(directory)
    .fetch_optional(db)
    .await?
    .is_some()
    {
        return Err(ApiError::BadRequest("this Chrome profile is already in Muse Hub"));
    }
    let row = sqlx::query_as::<_, ProfileRow>(
        "INSERT INTO profiles (name, data_dir_path, purpose, storage_kind, chrome_profile_directory, user_data_root_path) VALUES (?, ?, ?, 'existing', ?, ?) RETURNING *",
    )
    .bind(name)
    .bind(profile_text)
    .bind(input.purpose.trim())
    .bind(directory)
    .bind(root_text)
    .fetch_one(db)
    .await?;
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
    let row = sqlx::query_as::<_, ProfileRow>(
        "UPDATE profiles SET name = ?, purpose = ?, updated_at = CURRENT_TIMESTAMP WHERE id = ? RETURNING *",
    ).bind(name).bind(input.purpose.trim()).bind(id).fetch_optional(db).await?
        .ok_or(ApiError::NotFound)?;
    let mut system = System::new();
    system.refresh_processes_specifics(
        ProcessesToUpdate::All,
        true,
        ProcessRefreshKind::nothing().with_cmd(UpdateKind::Always),
    );
    let is_running = row_matches_process(&system, &row);
    let status = profile_process_status(&row, is_running);
    Ok(row.into_view(is_running, status))
}

pub fn chrome_info() -> ChromeInfo {
    resolve_chrome()
        .map(|(path, source)| ChromeInfo {
            path: Some(path.to_string_lossy().into_owned()),
            source: Some(source),
        })
        .unwrap_or(ChromeInfo {
            path: None,
            source: None,
        })
}

pub fn discover_existing_profiles() -> Result<Vec<ExistingChromeProfile>, ApiError> {
    let Some(root) = chrome_user_data_root()? else {
        return Ok(Vec::new());
    };
    let canonical_root = root
        .canonicalize()
        .map_err(|error| ApiError::Internal(error.into()))?;
    let local_state = canonical_root.join("Local State");
    let contents = match std::fs::read_to_string(local_state) {
        Ok(contents) => contents,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(_) => {
            return Err(ApiError::ServiceUnavailable(
                "Chrome profile metadata could not be read",
            ));
        }
    };
    let state: serde_json::Value = serde_json::from_str(&contents)
        .map_err(|_| ApiError::ServiceUnavailable("Chrome profile metadata is invalid"))?;
    let Some(info_cache) = state
        .pointer("/profile/info_cache")
        .and_then(serde_json::Value::as_object)
    else {
        return Ok(Vec::new());
    };
    let mut candidates = info_cache
        .iter()
        .filter_map(|(directory, info)| {
            if !is_safe_profile_directory(directory) {
                return None;
            }
            let path = canonical_root.join(directory);
            let canonical_path = path.canonicalize().ok()?;
            if canonical_path.parent() != Some(canonical_root.as_path()) || !canonical_path.is_dir()
            {
                return None;
            }
            Some(ExistingChromeProfile {
                directory: directory.clone(),
                name: info
                    .get("name")
                    .and_then(serde_json::Value::as_str)
                    .filter(|name| !name.trim().is_empty())
                    .unwrap_or(directory)
                    .to_owned(),
                user_data_root_path: canonical_root.to_string_lossy().into_owned(),
            })
        })
        .collect::<Vec<_>>();
    candidates.sort_by(|left, right| left.name.to_lowercase().cmp(&right.name.to_lowercase()));
    Ok(candidates)
}

fn chrome_user_data_root() -> Result<Option<PathBuf>, ApiError> {
    if let Some(path) = env::var_os("MUSE_HUB_CHROME_USER_DATA_DIR") {
        let path = PathBuf::from(path);
        if !path.is_dir() {
            return Err(ApiError::ServiceUnavailable(
                "MUSE_HUB_CHROME_USER_DATA_DIR is not an existing directory",
            ));
        }
        return Ok(Some(path));
    }
    let candidate = platform_user_data_root();
    Ok(candidate.filter(|path| path.is_dir()))
}

fn is_safe_profile_directory(directory: &str) -> bool {
    !directory.is_empty()
        && directory != "."
        && directory != ".."
        && Path::new(directory).components().count() == 1
        && Path::new(directory)
            .file_name()
            .is_some_and(|name| name == directory)
}

#[cfg(target_os = "windows")]
fn platform_user_data_root() -> Option<PathBuf> {
    dirs::data_local_dir().map(|path| path.join("Google/Chrome/User Data"))
}

#[cfg(target_os = "macos")]
fn platform_user_data_root() -> Option<PathBuf> {
    dirs::home_dir().map(|path| path.join("Library/Application Support/Google/Chrome"))
}

#[cfg(target_os = "linux")]
fn platform_user_data_root() -> Option<PathBuf> {
    dirs::config_dir().map(|path| path.join("google-chrome"))
}

#[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "linux")))]
fn platform_user_data_root() -> Option<PathBuf> {
    None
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
    let is_running = row_matches_process(&system, &row);
    let (chrome_path, _) = resolve_chrome().ok_or(ApiError::ServiceUnavailable(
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
    let tracked = process_matches_profile(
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
    let row = sqlx::query_as::<_, ProfileRow>(
        "UPDATE profiles SET last_known_pid = ?, updated_at = CURRENT_TIMESTAMP WHERE id = ? RETURNING *",
    )
    .bind(i64::from(child_pid))
    .bind(id)
    .fetch_one(db)
    .await?;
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
    let candidate = discover_existing_profiles()?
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

fn profile_process_status(row: &ProfileRow, is_running: bool) -> &'static str {
    if is_running {
        "active"
    } else if row.storage_kind == "existing" {
        "not_tracked"
    } else {
        "closed"
    }
}

fn row_matches_process(system: &System, row: &ProfileRow) -> bool {
    if row.storage_kind == "managed" {
        return row
            .last_known_pid
            .and_then(|pid| u32::try_from(pid).ok())
            .map(Pid::from_u32)
            .and_then(|pid| system.process(pid))
            .is_some_and(|process| {
                is_chrome_process(process.name())
                    && matches_profile_process(
                        process.cmd(),
                        Path::new(&row.data_dir_path),
                        "Default",
                        false,
                    )
            });
    }
    let Some(root) = row.user_data_root_path.as_deref().map(Path::new) else {
        return false;
    };
    system.processes().values().any(|process| {
        is_chrome_process(process.name())
            && matches_profile_process(process.cmd(), root, &row.chrome_profile_directory, true)
    })
}

fn is_chrome_process(name: &std::ffi::OsStr) -> bool {
    let name = name.to_string_lossy().to_ascii_lowercase();
    name.contains("chrome") || name.contains("chromium")
}

fn process_matches_profile(
    pid: Pid,
    user_data_root: &Path,
    profile_directory: &str,
    require_profile_directory: bool,
) -> bool {
    let mut system = System::new();
    system.refresh_processes_specifics(
        ProcessesToUpdate::Some(&[pid]),
        true,
        ProcessRefreshKind::nothing().with_cmd(UpdateKind::Always),
    );
    system.process(pid).is_some_and(|process| {
        is_chrome_process(process.name())
            && matches_profile_process(
                process.cmd(),
                user_data_root,
                profile_directory,
                require_profile_directory,
            )
    })
}

fn matches_profile_process(
    command: &[std::ffi::OsString],
    user_data_root: &Path,
    profile_directory: &str,
    require_profile_directory: bool,
) -> bool {
    let expected_root = user_data_root.to_string_lossy();
    let has_matching_root = command.iter().any(|argument| {
        argument
            .to_string_lossy()
            .strip_prefix("--user-data-dir=")
            .is_some_and(|actual| {
                actual
                    .trim_matches('"')
                    .eq_ignore_ascii_case(expected_root.as_ref())
            })
    });
    let has_matching_profile = command.iter().any(|argument| {
        argument
            .to_string_lossy()
            .strip_prefix("--profile-directory=")
            .is_some_and(|actual| actual.trim_matches('"') == profile_directory)
    });
    has_matching_root && (!require_profile_directory || has_matching_profile)
}

fn resolve_chrome() -> Option<(PathBuf, String)> {
    if let Some(configured) = env::var_os("MUSE_HUB_CHROME_PATH") {
        let path = PathBuf::from(configured);
        if path.is_file() {
            return path
                .canonicalize()
                .ok()
                .map(|path| (path, "MUSE_HUB_CHROME_PATH".to_owned()));
        }
        return None;
    }
    for (candidate, source) in platform_candidates() {
        if candidate.is_file() {
            if let Ok(path) = candidate.canonicalize() {
                return Some((path, source));
            }
        }
    }
    find_on_path(&[
        "chrome.exe",
        "google-chrome",
        "google-chrome-stable",
        "chromium",
        "chromium-browser",
    ])
    .map(|path| (path, "PATH".to_owned()))
}

#[cfg(target_os = "windows")]
fn platform_candidates() -> Vec<(PathBuf, String)> {
    [
        env::var_os("PROGRAMFILES"),
        env::var_os("PROGRAMFILES(X86)"),
        env::var_os("LOCALAPPDATA"),
    ]
    .into_iter()
    .flatten()
    .map(|root| {
        (
            PathBuf::from(root).join("Google/Chrome/Application/chrome.exe"),
            "standard Windows installation path".to_owned(),
        )
    })
    .collect()
}

#[cfg(target_os = "macos")]
fn platform_candidates() -> Vec<(PathBuf, String)> {
    vec![(
        PathBuf::from("/Applications/Google Chrome.app/Contents/MacOS/Google Chrome"),
        "standard macOS installation path".to_owned(),
    )]
}

#[cfg(target_os = "linux")]
fn platform_candidates() -> Vec<(PathBuf, String)> {
    Vec::new()
}

#[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "linux")))]
fn platform_candidates() -> Vec<(PathBuf, String)> {
    Vec::new()
}

fn find_on_path(names: &[&str]) -> Option<PathBuf> {
    let path = env::var_os("PATH")?;
    env::split_paths(&path)
        .flat_map(|directory| names.iter().map(move |name| directory.join(name)))
        .find(|candidate| candidate.is_file())
}
