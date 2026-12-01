use serde::Serialize;
use std::{env, path::PathBuf};

use crate::error::ApiError;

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
            let canonical_path = canonical_root.join(directory).canonicalize().ok()?;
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

pub fn is_safe_profile_directory(directory: &str) -> bool {
    !directory.is_empty()
        && directory != "."
        && directory != ".."
        && std::path::Path::new(directory).components().count() == 1
        && std::path::Path::new(directory)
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

pub fn resolve_chrome() -> Option<(PathBuf, String)> {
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
