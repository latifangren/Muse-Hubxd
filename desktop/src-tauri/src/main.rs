mod accounts;
mod commands;
mod windows;

use std::{
    fs,
    sync::{
        Mutex,
        atomic::{AtomicBool, Ordering},
    },
};
use tauri::{Manager, WebviewUrl, WebviewWindow, WebviewWindowBuilder, WindowEvent};

fn install_dashboard_close_handler(window: &WebviewWindow) {
    let dashboard = window.clone();
    window.on_window_event(move |event| {
        let WindowEvent::CloseRequested { api, .. } = event else { return; };
        api.prevent_close();
        let app = dashboard.app_handle();
        let state = app.state::<commands::AppState>();
        if state.shutting_down.compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst).is_err() {
            return;
        }
        let dashboard = dashboard.clone();
        let app = app.clone();
        tauri::async_runtime::spawn(async move {
            let state = app.state::<commands::AppState>();
            let _lifecycle = state.lifecycle.lock().await;
            let result = state.windows.close_all(&app).await.and_then(|_| {
                // Destroy last: close() would recursively request shutdown again.
                dashboard.destroy().map_err(|_| "Dashboard belum dapat ditutup. Coba kembali.".to_owned())
            });
            if let Err(error) = result {
                state.shutting_down.store(false, Ordering::SeqCst);
                let message = serde_json::to_string(&error).expect("string serialization");
                if dashboard.eval(&format!(
                    "window.dispatchEvent(new CustomEvent('muse-hub-error', {{ detail: {message} }}));"
                )).is_err() {
                    eprintln!("Pesan kegagalan penutupan tidak dapat ditampilkan pada dashboard.");
                }
            }
        });
    });
}

fn main() {
    let result = tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            commands::list_accounts,
            commands::create_account,
            commands::rename_account,
            commands::archive_account,
            commands::restore_account,
            commands::open_account,
            commands::close_account,
            commands::close_all_accounts,
        ])
        .setup(|app| {
            windows::check_runtime().map_err(std::io::Error::other)?;
            let data_dir = app.path().app_local_data_dir()?;
            let store = accounts::AccountStore::load(&data_dir).map_err(std::io::Error::other)?;
            let policy =
                windows::NavigationPolicy::from_environment().map_err(std::io::Error::other)?;
            #[cfg(feature = "test-fixture")]
            let driver = policy.driver.clone();
            let dashboard_dir = data_dir.join("dashboard");
            fs::create_dir_all(&dashboard_dir)?;
            app.manage(commands::AppState {
                store: Mutex::new(store),
                windows: windows::AccountWindows::new(data_dir, policy),
                lifecycle: tauri::async_runtime::Mutex::new(()),
                shutting_down: AtomicBool::new(false),
            });
            let builder = WebviewWindowBuilder::new(
                app.handle(),
                "dashboard",
                WebviewUrl::App("index.html".into()),
            )
            .title("Muse Hub")
            .inner_size(1200.0, 800.0)
            .data_directory(dashboard_dir)
            .on_navigation(windows::dashboard_url_allowed)
            .on_new_window(|_, _| tauri::webview::NewWindowResponse::Deny);
            #[cfg(feature = "test-fixture")]
            let builder = builder.on_page_load(move |window, payload| {
                if payload.event() == tauri::webview::PageLoadEvent::Finished
                    && window.label() == "dashboard"
                    && windows::dashboard_url_allowed(payload.url())
                {
                    if let Some(driver) = &driver {
                        if window.eval(driver).is_err() {
                            eprintln!("Driver pengujian dashboard tidak dapat dijalankan.");
                        }
                    }
                }
            });
            let dashboard = builder.build()?;
            install_dashboard_close_handler(&dashboard);
            Ok(())
        })
        .run(tauri::generate_context!());

    if let Err(error) = result {
        eprintln!("Muse Hub tidak dapat dimulai: {error}");
        std::process::exit(1);
    }
}
