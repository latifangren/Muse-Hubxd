use crate::{
    accounts::{Account, DEFAULT_ID},
    commands::AppState,
};
use std::{
    collections::{HashMap, HashSet},
    fs,
    path::{Path, PathBuf},
    sync::Mutex,
    time::Duration,
};
use tauri::{
    AppHandle, Manager, Url, WebviewUrl, WebviewWindow, WebviewWindowBuilder, WindowEvent,
    webview::{NewWindowFeatures, NewWindowResponse},
};
use uuid::Uuid;

const MAX_POPUPS: usize = 8;
type NativeBuilder<'a> = WebviewWindowBuilder<'a, tauri::Wry, AppHandle>;

pub fn dashboard_url_allowed(url: &Url) -> bool {
    let origin_allowed = matches!(
        (url.scheme(), url.host_str()),
        ("tauri", Some("localhost")) | ("http" | "https", Some("tauri.localhost"))
    );
    origin_allowed
        && url.port().is_none()
        && url.username().is_empty()
        && url.password().is_none()
        && matches!(url.path(), "" | "/" | "/index.html")
        && url.query().is_none()
        && url.fragment().is_none()
}

#[derive(Clone)]
pub struct NavigationPolicy {
    pub target: Url,
    fixture: bool,
    #[cfg(feature = "test-fixture")]
    pub driver: Option<String>,
}

impl NavigationPolicy {
    pub fn from_environment() -> Result<Self, String> {
        #[cfg(feature = "test-fixture")]
        {
            let fixture = std::env::var_os("MUSE_HUB_TEST_URL");
            let driver_path = std::env::var_os("MUSE_HUB_TEST_DRIVER");
            if let Some(value) = fixture {
                let target = validate_fixture_url(&value.to_string_lossy())?;
                let driver = driver_path
                    .map(fs::read_to_string)
                    .transpose()
                    .map_err(|_| "Skrip pengujian dashboard tidak dapat dibaca.".to_owned())?;
                return Ok(Self {
                    target,
                    fixture: true,
                    driver,
                });
            }
            if driver_path.is_some() {
                return Err("Driver pengujian memerlukan MUSE_HUB_TEST_URL yang valid.".into());
            }
        }
        Ok(Self {
            target: Url::parse("https://muse.ai").expect("static Muse URL"),
            fixture: false,
            #[cfg(feature = "test-fixture")]
            driver: None,
        })
    }

    pub fn allows(&self, url: &Url, popup: bool) -> bool {
        if popup && url.as_str() == "about:blank" {
            return true;
        }
        if matches!(url.host_str(), Some("tauri.localhost" | "ipc.localhost")) {
            return false;
        }
        if url.scheme() == "https" {
            return true;
        }
        self.fixture
            && url.scheme() == "http"
            && url.origin() == self.target.origin()
            && url.username().is_empty()
            && url.password().is_none()
    }
}

#[cfg(any(test, feature = "test-fixture"))]
fn validate_fixture_url(value: &str) -> Result<Url, String> {
    let url = Url::parse(value).map_err(|_| "URL fixture pengujian tidak valid.".to_owned())?;
    if url.scheme() != "http"
        || url.host_str() != Some("127.0.0.1")
        || url.port().is_none()
        || !url.username().is_empty()
        || url.password().is_some()
    {
        return Err("Fixture harus menggunakan http://127.0.0.1:<port>/ tanpa kredensial.".into());
    }
    Ok(url)
}

// Keep both historical default profile locations unchanged.
pub fn profile_directory(base: &Path, id: Uuid, windows: bool) -> PathBuf {
    if windows {
        base.join("webview")
    } else {
        base.join("profiles").join(if id == DEFAULT_ID {
            "default".into()
        } else {
            id.to_string()
        })
    }
}

fn configure_profile<'a>(
    builder: NativeBuilder<'a>,
    base: &Path,
    id: Uuid,
) -> Result<NativeBuilder<'a>, String> {
    let directory = profile_directory(base, id, cfg!(target_os = "windows"));
    fs::create_dir_all(&directory)
        .map_err(|_| "Direktori profil akun tidak dapat dibuat.".to_owned())?;
    let builder = builder.data_directory(directory);
    #[cfg(target_os = "windows")]
    let builder = builder.profile_identifier(*id.as_bytes());
    Ok(builder)
}

pub fn check_runtime() -> Result<(), String> {
    #[cfg(target_os = "windows")]
    {
        let version = tauri::webview_version().map_err(|_| "WebView2 Runtime tidak ditemukan. Pasang Microsoft Edge WebView2 Runtime 101 atau lebih baru.".to_owned())?;
        let parts = version
            .split('.')
            .map(str::parse::<u32>)
            .collect::<Result<Vec<_>, _>>()
            .map_err(|_| "Versi WebView2 Runtime tidak dapat diverifikasi.".to_owned())?;
        if parts.len() != 4 || parts[0] < 101 {
            return Err(
                "Muse Hub memerlukan Microsoft Edge WebView2 Runtime 101 atau lebih baru.".into(),
            );
        }
    }
    Ok(())
}

struct Group {
    generation: Uuid,
    root: String,
    popups: HashSet<String>,
    closing: bool,
}

pub struct AccountWindows {
    data_dir: PathBuf,
    pub policy: NavigationPolicy,
    groups: Mutex<HashMap<Uuid, Group>>,
}

fn root_label(id: Uuid, generation: Uuid) -> String {
    format!("account-{id}-{generation}")
}

fn group_label(label: &str, id: Uuid, generation: Uuid) -> bool {
    label == root_label(id, generation) || label.starts_with(&format!("popup-{generation}-"))
}

impl AccountWindows {
    pub fn new(data_dir: PathBuf, policy: NavigationPolicy) -> Self {
        Self {
            data_dir,
            policy,
            groups: Mutex::new(HashMap::new()),
        }
    }

    pub fn is_open(&self, app: &AppHandle, id: Uuid) -> bool {
        let prefix = format!("account-{id}-");
        app.webview_windows()
            .keys()
            .any(|label| label.starts_with(&prefix))
    }

    pub fn open(&self, app: &AppHandle, account: &Account) -> Result<(), String> {
        let prefix = format!("account-{}-", account.id);
        if let Some(window) = app
            .webview_windows()
            .into_iter()
            .find_map(|(label, window)| label.starts_with(&prefix).then_some(window))
        {
            window
                .show()
                .and_then(|_| window.unminimize())
                .and_then(|_| window.set_focus())
                .map_err(|_| "Jendela akun tidak dapat ditampilkan.".to_owned())?;
            return Ok(());
        }
        let generation = Uuid::new_v4();
        let label = root_label(account.id, generation);
        self.groups
            .lock()
            .map_err(|_| "Status jendela tidak tersedia.".to_owned())?
            .insert(
                account.id,
                Group {
                    generation,
                    root: label.clone(),
                    popups: HashSet::new(),
                    closing: false,
                },
            );
        let result = self.build(
            app,
            account.id,
            generation,
            &label,
            WebviewUrl::External(self.policy.target.clone()),
            None,
            &account.name,
        );
        if result.is_err() {
            self.remove_generation(account.id, generation);
        }
        result.map(|_| ())
    }

    fn remove_generation(&self, id: Uuid, generation: Uuid) {
        if let Ok(mut groups) = self.groups.lock() {
            if groups
                .get(&id)
                .is_some_and(|group| group.generation == generation)
            {
                groups.remove(&id);
            }
        }
    }

    fn build(
        &self,
        app: &AppHandle,
        id: Uuid,
        generation: Uuid,
        label: &str,
        url: WebviewUrl,
        features: Option<NewWindowFeatures>,
        title: &str,
    ) -> Result<WebviewWindow, String> {
        let popup = features.is_some();
        let policy = self.policy.clone();
        let popup_app = app.clone();
        let source_label = label.to_owned();
        let builder = WebviewWindowBuilder::new(app, label, url)
            .title(title)
            .inner_size(1200.0, 800.0)
            .on_navigation(move |url| policy.allows(url, popup))
            .on_new_window(move |url, features| {
                let state = popup_app.state::<AppState>();
                state
                    .windows
                    .popup(&popup_app, id, generation, &source_label, &url, features)
            });
        let builder = configure_profile(builder, &self.data_dir, id)?;
        let builder = if let Some(features) = features {
            builder.window_features(features)
        } else {
            builder
        };
        let window = builder
            .build()
            .map_err(|_| "Jendela akun tidak dapat dibuat.".to_owned())?;
        let event_app = app.clone();
        let event_label = label.to_owned();
        window.on_window_event(move |event| {
            if popup {
                if matches!(event, WindowEvent::Destroyed) {
                    let state = event_app.state::<AppState>();
                    if let Ok(mut groups) = state.windows.groups.lock() {
                        if let Some(group) = groups
                            .get_mut(&id)
                            .filter(|group| group.generation == generation)
                        {
                            group.popups.remove(&event_label);
                        }
                    }
                }
            } else if matches!(
                event,
                WindowEvent::CloseRequested { .. } | WindowEvent::Destroyed
            ) {
                if let WindowEvent::CloseRequested { api, .. } = event {
                    api.prevent_close();
                }
                let app = event_app.clone();
                tauri::async_runtime::spawn(async move {
                    let state = app.state::<AppState>();
                    let _lifecycle = state.lifecycle.lock().await;
                    if state
                        .windows
                        .close_generation(&app, id, generation)
                        .await
                        .is_err()
                    {
                        eprintln!("Jendela akun atau popup belum dapat ditutup.");
                    }
                });
            }
        });
        Ok(window)
    }

    fn popup(
        &self,
        app: &AppHandle,
        id: Uuid,
        generation: Uuid,
        source: &str,
        url: &Url,
        features: NewWindowFeatures,
    ) -> NewWindowResponse<tauri::Wry> {
        if !self.policy.allows(url, true) {
            return NewWindowResponse::Deny;
        }
        let label = format!("popup-{generation}-{}", Uuid::new_v4());
        let reserved = self
            .groups
            .lock()
            .ok()
            .and_then(|mut groups| {
                let group = groups.get_mut(&id)?;
                if group.generation != generation
                    || group.closing
                    || group.popups.len() >= MAX_POPUPS
                    || (group.root != source && !group.popups.contains(source))
                {
                    return None;
                }
                group.popups.insert(label.clone());
                Some(())
            })
            .is_some();
        if !reserved {
            return NewWindowResponse::Deny;
        }
        // The engine navigates this related webview to the requested URL itself.
        // Starting at about:blank preserves opener/postMessage and delayed navigation.
        let result = self.build(
            app,
            id,
            generation,
            &label,
            WebviewUrl::External(Url::parse("about:blank").expect("static blank URL")),
            Some(features),
            "Muse",
        );
        match result {
            Ok(window) => {
                let live = self.groups.lock().ok().is_some_and(|groups| {
                    groups
                        .get(&id)
                        .is_some_and(|group| group.generation == generation && !group.closing)
                });
                if live {
                    NewWindowResponse::Create { window }
                } else {
                    let _ = window.destroy();
                    NewWindowResponse::Deny
                }
            }
            Err(_) => {
                if let Ok(mut groups) = self.groups.lock() {
                    if let Some(group) = groups
                        .get_mut(&id)
                        .filter(|group| group.generation == generation)
                    {
                        group.popups.remove(&label);
                    }
                }
                eprintln!("Popup Muse tidak dapat dibuat.");
                NewWindowResponse::Deny
            }
        }
    }

    pub async fn close(&self, app: &AppHandle, id: Uuid) -> Result<(), String> {
        let generation = self
            .groups
            .lock()
            .map_err(|_| "Status jendela tidak tersedia.".to_owned())?
            .get(&id)
            .map(|group| group.generation);
        if let Some(generation) = generation {
            self.close_generation(app, id, generation).await?;
        }
        Ok(())
    }

    async fn close_generation(
        &self,
        app: &AppHandle,
        id: Uuid,
        generation: Uuid,
    ) -> Result<(), String> {
        {
            let mut groups = self
                .groups
                .lock()
                .map_err(|_| "Status jendela tidak tersedia.".to_owned())?;
            let Some(group) = groups
                .get_mut(&id)
                .filter(|group| group.generation == generation)
            else {
                return Ok(());
            };
            group.closing = true;
        }
        let mut windows = app
            .webview_windows()
            .into_iter()
            .filter(|(label, _)| group_label(label, id, generation))
            .collect::<Vec<_>>();
        // Destroy child windows before their opener; no navigation/unload veto.
        windows.sort_by_key(|(label, _)| label.starts_with("account-"));
        let mut failed = false;
        for (_, window) in windows {
            if destroy_and_wait(window).await.is_err() {
                failed = true;
            }
        }
        if failed {
            return Err("Jendela akun atau popup gagal ditutup. Coba tutup kembali.".into());
        }
        self.remove_generation(id, generation);
        Ok(())
    }

    pub async fn close_all(&self, app: &AppHandle) -> Result<(), String> {
        let ids = self
            .groups
            .lock()
            .map_err(|_| "Status jendela tidak tersedia.".to_owned())?
            .keys()
            .copied()
            .collect::<Vec<_>>();
        let mut failed = false;
        for id in ids {
            if self.close(app, id).await.is_err() {
                failed = true;
            }
        }
        if failed {
            Err("Sebagian jendela akun belum dapat ditutup.".into())
        } else {
            Ok(())
        }
    }
}

async fn destroy_and_wait(window: WebviewWindow) -> Result<(), String> {
    let (sender, receiver) = tokio::sync::oneshot::channel();
    let sender = Mutex::new(Some(sender));
    window.on_window_event(move |event| {
        if matches!(event, WindowEvent::Destroyed) {
            if let Ok(mut sender) = sender.lock() {
                if let Some(sender) = sender.take() {
                    let _ = sender.send(());
                }
            }
        }
    });
    window
        .destroy()
        .map_err(|_| "Jendela tidak dapat ditutup.".to_owned())?;
    tokio::time::timeout(Duration::from_secs(5), receiver)
        .await
        .map_err(|_| "Penutupan jendela belum selesai.".to_owned())?
        .map_err(|_| "Konfirmasi penutupan jendela tidak tersedia.".to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_profile_stays_stable_and_new_profiles_are_distinct() {
        let base = Path::new("data");
        let id = Uuid::new_v4();
        assert_eq!(
            profile_directory(base, DEFAULT_ID, false),
            base.join("profiles/default")
        );
        assert_eq!(
            profile_directory(base, id, false),
            base.join("profiles").join(id.to_string())
        );
        assert_ne!(
            profile_directory(base, DEFAULT_ID, false),
            profile_directory(base, id, false)
        );
        assert_eq!(
            profile_directory(base, DEFAULT_ID, true),
            base.join("webview")
        );
        assert_eq!(profile_directory(base, id, true), base.join("webview"));
        assert_eq!(
            *DEFAULT_ID.as_bytes(),
            [
                0x5b, 0x9e, 0x6a, 0x7f, 0x20, 0x32, 0x4d, 0x19, 0xa8, 0x6f, 0xd3, 0x2a, 0x6b, 0x42,
                0x19, 0xc5
            ]
        );
        assert_ne!(id.as_bytes(), DEFAULT_ID.as_bytes());
    }

    #[test]
    fn dashboard_origin_and_path_are_exact() {
        for value in [
            "tauri://localhost",
            "tauri://localhost/index.html",
            "http://tauri.localhost/",
            "https://tauri.localhost/index.html",
        ] {
            assert!(
                dashboard_url_allowed(&Url::parse(value).unwrap()),
                "{value}"
            );
        }
        for value in [
            "https://muse.ai/",
            "http://localhost/",
            "http://tauri.localhost:9999/",
            "tauri://localhost/other",
            "tauri://localhost/index.html?x=1",
            "tauri://localhost/#x",
            "https://tauri.localhost.evil/",
            "file:///index.html",
            "about:blank",
            "http://user@tauri.localhost/",
        ] {
            assert!(
                !dashboard_url_allowed(&Url::parse(value).unwrap()),
                "{value}"
            );
        }
    }

    #[test]
    fn account_navigation_and_popup_bootstrap_policy() {
        let policy = NavigationPolicy {
            target: Url::parse("https://muse.ai").unwrap(),
            fixture: false,
            #[cfg(feature = "test-fixture")]
            driver: None,
        };
        for value in ["https://muse.ai/", "https://accounts.example.com/login"] {
            assert!(policy.allows(&Url::parse(value).unwrap(), false));
        }
        for value in [
            "http://muse.ai",
            "http://127.0.0.1:8123/",
            "https://tauri.localhost/",
            "https://ipc.localhost/",
            "tauri://localhost/",
            "file:///tmp/x",
            "data:text/html,test",
            "javascript:alert(1)",
            "about:blank",
        ] {
            assert!(
                !policy.allows(&Url::parse(value).unwrap(), false),
                "{value}"
            );
        }
        assert!(policy.allows(&Url::parse("about:blank").unwrap(), true));
        assert!(!policy.allows(&Url::parse("tauri://localhost/").unwrap(), true));
    }

    #[test]
    fn fixture_validation_and_same_origin_http_only() {
        for value in [
            "https://127.0.0.1:8123/",
            "http://localhost:8123/",
            "http://127.0.0.1/",
            "http://user:secret@127.0.0.1:8123/",
            "file:///tmp/x",
        ] {
            assert!(validate_fixture_url(value).is_err(), "{value}");
        }
        let policy = NavigationPolicy {
            target: validate_fixture_url("http://127.0.0.1:8123/account").unwrap(),
            fixture: true,
            #[cfg(feature = "test-fixture")]
            driver: None,
        };
        assert!(policy.allows(&Url::parse("http://127.0.0.1:8123/popup").unwrap(), true));
        assert!(!policy.allows(&Url::parse("http://127.0.0.1:8124/").unwrap(), true));
        assert!(!policy.allows(&Url::parse("http://localhost:8123/").unwrap(), true));
        assert!(!policy.allows(&Url::parse("http://u@127.0.0.1:8123/").unwrap(), true));
    }

    #[test]
    fn old_generation_cannot_match_new_windows() {
        let id = Uuid::new_v4();
        let old = Uuid::new_v4();
        let new = Uuid::new_v4();
        assert!(!group_label(&root_label(id, new), id, old));
        assert!(!group_label(
            &format!("popup-{new}-{}", Uuid::new_v4()),
            id,
            old
        ));
        assert!(group_label(&root_label(id, old), id, old));
    }
}
