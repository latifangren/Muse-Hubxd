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
    created_at: String,
    updated_at: String,
}

impl ProfileRow {
    fn into_view(self, is_running: bool) -> Profile {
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
    let pids: Vec<Pid> = rows
        .iter()
        .filter_map(|row| row.last_known_pid)
        .filter_map(|pid| u32::try_from(pid).ok())
        .map(Pid::from_u32)
        .collect();
    if !pids.is_empty() {
        system.refresh_processes_specifics(
            ProcessesToUpdate::Some(&pids),
            true,
            ProcessRefreshKind::nothing().with_cmd(UpdateKind::Always),
        );
    }
    Ok(rows
        .into_iter()
        .map(|row| {
            let is_running = row
                .last_known_pid
                .and_then(|pid| u32::try_from(pid).ok())
                .map(Pid::from_u32)
                .and_then(|pid| system.process(pid))
                .is_some_and(|process| {
                    let name = process.name().to_string_lossy().to_ascii_lowercase();
                    (name.contains("chrome") || name.contains("chromium"))
                        && matches_profile_process(process.cmd(), Path::new(&row.data_dir_path))
                });
            row.into_view(is_running)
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
    Ok(row.into_view(false))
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
    let is_running = row
        .last_known_pid
        .and_then(|pid| u32::try_from(pid).ok())
        .map(Pid::from_u32)
        .is_some_and(|pid| process_matches_profile(pid, Path::new(&row.data_dir_path)));
    Ok(row.into_view(is_running))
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
    let profile_path = storage::validate_profile_path(Path::new(&row.data_dir_path))
        .map_err(ApiError::Internal)?;
    if !profile_path.is_dir() {
        return Err(ApiError::BadRequest(
            "profile data directory is missing; recreate this profile",
        ));
    }
    let is_running = row
        .last_known_pid
        .and_then(|pid| u32::try_from(pid).ok())
        .map(Pid::from_u32)
        .is_some_and(|pid| process_matches_profile(pid, &profile_path));
    if is_running && url.is_none() {
        return Ok(row.into_view(true));
    }
    let (chrome_path, _) = resolve_chrome().ok_or(ApiError::ServiceUnavailable(
        "Chrome was not found. Set MUSE_HUB_CHROME_PATH to the browser executable.",
    ))?;
    let mut command = Command::new(chrome_path);
    command
        .arg(format!("--user-data-dir={}", profile_path.display()))
        .arg("--no-first-run");
    if let Some(url) = url {
        command.arg(url);
    }
    let child = command
        .spawn()
        .map_err(|error| ApiError::Internal(error.into()))?;
    if is_running {
        tokio::task::spawn_blocking(move || {
            let mut child = child;
            let _ = child.wait();
        });
        return Ok(row.into_view(true));
    }
    let pid = i64::from(child.id());
    tokio::task::spawn_blocking(move || {
        let mut child = child;
        let _ = child.wait();
    });
    let row = sqlx::query_as::<_, ProfileRow>(
        "UPDATE profiles SET last_known_pid = ?, updated_at = CURRENT_TIMESTAMP WHERE id = ? RETURNING *",
    )
    .bind(pid)
    .bind(id)
    .fetch_one(db)
    .await?;
    Ok(row.into_view(true))
}

fn process_matches_profile(pid: Pid, path: &Path) -> bool {
    let mut system = System::new();
    system.refresh_processes_specifics(
        ProcessesToUpdate::Some(&[pid]),
        true,
        ProcessRefreshKind::nothing().with_cmd(UpdateKind::Always),
    );
    system.process(pid).is_some_and(|process| {
        let name = process.name().to_string_lossy().to_ascii_lowercase();
        (name.contains("chrome") || name.contains("chromium"))
            && matches_profile_process(process.cmd(), path)
    })
}

fn matches_profile_process(command: &[std::ffi::OsString], path: &Path) -> bool {
    let expected = path.to_string_lossy();
    command.iter().any(|argument| {
        let argument = argument.to_string_lossy();
        argument
            .strip_prefix("--user-data-dir=")
            .is_some_and(|actual| {
                actual
                    .trim_matches('"')
                    .eq_ignore_ascii_case(expected.as_ref())
            })
    })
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
