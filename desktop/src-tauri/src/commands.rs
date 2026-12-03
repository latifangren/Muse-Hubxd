use crate::{
    accounts::{AccountStore, parse_id},
    windows::{AccountWindows, dashboard_url_allowed},
};
use serde::Serialize;
use std::sync::{
    Mutex, MutexGuard,
    atomic::{AtomicBool, Ordering},
};
use tauri::{AppHandle, State, Url, WebviewWindow};

pub struct AppState {
    pub store: Mutex<AccountStore>,
    pub windows: AccountWindows,
    pub lifecycle: tauri::async_runtime::Mutex<()>,
    pub shutting_down: AtomicBool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AccountSnapshot {
    id: String,
    name: String,
    archived: bool,
    is_open: bool,
}

#[derive(Serialize)]
pub struct Snapshot {
    accounts: Vec<AccountSnapshot>,
}

impl AppState {
    pub fn ensure_running(&self) -> Result<(), String> {
        ensure_running(&self.shutting_down)
    }

    fn store(&self) -> Result<MutexGuard<'_, AccountStore>, String> {
        self.store
            .lock()
            .map_err(|_| "Data akun sedang tidak tersedia.".into())
    }

    fn snapshot(&self, app: &AppHandle) -> Result<Snapshot, String> {
        let accounts = self.store()?.accounts().to_vec();
        Ok(Snapshot {
            accounts: accounts
                .into_iter()
                .map(|account| AccountSnapshot {
                    id: account.id.to_string(),
                    name: account.name,
                    archived: account.archived,
                    is_open: self.windows.is_open(app, account.id),
                })
                .collect(),
        })
    }
}

fn ensure_running(shutting_down: &AtomicBool) -> Result<(), String> {
    if shutting_down.load(Ordering::SeqCst) {
        Err("Aplikasi sedang ditutup.".into())
    } else {
        Ok(())
    }
}

fn authorize(label: &str, url: &Url) -> Result<(), String> {
    if label == "dashboard" && dashboard_url_allowed(url) {
        Ok(())
    } else {
        Err("Perintah ini hanya tersedia dari dashboard lokal Muse Hub.".into())
    }
}

fn guard(window: &WebviewWindow) -> Result<(), String> {
    let url = window
        .url()
        .map_err(|_| "Asal jendela tidak dapat diverifikasi.".to_owned())?;
    authorize(window.label(), &url)
}

#[tauri::command]
pub async fn list_accounts(
    window: WebviewWindow,
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<Snapshot, String> {
    guard(&window)?;
    let _lifecycle = state.lifecycle.lock().await;
    state.ensure_running()?;
    state.snapshot(&app)
}

#[tauri::command]
pub async fn create_account(
    window: WebviewWindow,
    app: AppHandle,
    state: State<'_, AppState>,
    name: String,
) -> Result<Snapshot, String> {
    guard(&window)?;
    let _lifecycle = state.lifecycle.lock().await;
    state.ensure_running()?;
    state.store()?.create(&name)?;
    state.snapshot(&app)
}

#[tauri::command]
pub async fn rename_account(
    window: WebviewWindow,
    app: AppHandle,
    state: State<'_, AppState>,
    id: String,
    name: String,
) -> Result<Snapshot, String> {
    guard(&window)?;
    let id = parse_id(&id)?;
    let _lifecycle = state.lifecycle.lock().await;
    state.ensure_running()?;
    state.store()?.rename(id, &name)?;
    state.snapshot(&app)
}

#[tauri::command]
pub async fn archive_account(
    window: WebviewWindow,
    app: AppHandle,
    state: State<'_, AppState>,
    id: String,
) -> Result<Snapshot, String> {
    guard(&window)?;
    let id = parse_id(&id)?;
    let _lifecycle = state.lifecycle.lock().await;
    state.ensure_running()?;
    state.store()?.account(id)?;
    // Never publish archived=true until every native child has closed.
    state.windows.close(&app, id).await?;
    state.store()?.set_archived(id, true)?;
    state.snapshot(&app)
}

#[tauri::command]
pub async fn restore_account(
    window: WebviewWindow,
    app: AppHandle,
    state: State<'_, AppState>,
    id: String,
) -> Result<Snapshot, String> {
    guard(&window)?;
    let id = parse_id(&id)?;
    let _lifecycle = state.lifecycle.lock().await;
    state.ensure_running()?;
    state.store()?.set_archived(id, false)?;
    state.snapshot(&app)
}

#[tauri::command]
pub async fn open_account(
    window: WebviewWindow,
    app: AppHandle,
    state: State<'_, AppState>,
    id: String,
) -> Result<Snapshot, String> {
    guard(&window)?;
    let id = parse_id(&id)?;
    let _lifecycle = state.lifecycle.lock().await;
    state.ensure_running()?;
    let account = state.store()?.require_openable(id)?;
    state.windows.open(&app, &account)?;
    state.snapshot(&app)
}

#[tauri::command]
pub async fn close_account(
    window: WebviewWindow,
    app: AppHandle,
    state: State<'_, AppState>,
    id: String,
) -> Result<Snapshot, String> {
    guard(&window)?;
    let id = parse_id(&id)?;
    let _lifecycle = state.lifecycle.lock().await;
    state.ensure_running()?;
    state.store()?.account(id)?;
    state.windows.close(&app, id).await?;
    state.snapshot(&app)
}

#[tauri::command]
pub async fn close_all_accounts(
    window: WebviewWindow,
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<Snapshot, String> {
    guard(&window)?;
    let _lifecycle = state.lifecycle.lock().await;
    state.ensure_running()?;
    state.windows.close_all(&app).await?;
    state.snapshot(&app)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shutdown_gate_rejects_queued_commands_and_allows_retry_after_failure() {
        let shutting_down = AtomicBool::new(false);
        assert!(ensure_running(&shutting_down).is_ok());
        assert!(
            shutting_down
                .compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
                .is_ok()
        );
        assert_eq!(
            ensure_running(&shutting_down).unwrap_err(),
            "Aplikasi sedang ditutup."
        );
        assert!(
            shutting_down
                .compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
                .is_err()
        );
        shutting_down.store(false, Ordering::SeqCst);
        assert!(ensure_running(&shutting_down).is_ok());
    }

    #[test]
    fn command_guard_checks_both_native_identity_and_exact_local_url() {
        let local = Url::parse("tauri://localhost/index.html").unwrap();
        assert!(authorize("dashboard", &local).is_ok());
        assert!(authorize("account-test", &local).is_err());
        assert!(authorize("popup-test", &local).is_err());
        assert!(authorize("dashboard", &Url::parse("https://muse.ai/").unwrap()).is_err());
        assert!(authorize("dashboard", &Url::parse("http://127.0.0.1:8123/").unwrap()).is_err());
    }

    #[test]
    fn snapshot_is_the_frozen_camel_case_contract() {
        let value = serde_json::to_value(Snapshot {
            accounts: vec![AccountSnapshot {
                id: crate::accounts::DEFAULT_ID.to_string(),
                name: "Akun utama".into(),
                archived: false,
                is_open: true,
            }],
        })
        .unwrap();
        assert_eq!(value["accounts"][0]["isOpen"], true);
        assert_eq!(value["accounts"][0].as_object().unwrap().len(), 4);
    }
}
