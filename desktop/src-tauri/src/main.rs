use std::{error::Error, fs, path::PathBuf};
use tauri::{Manager, WebviewUrl, WebviewWindowBuilder};

type ShellWindowBuilder<'a> = WebviewWindowBuilder<'a, tauri::Wry, tauri::App>;

#[cfg(target_os = "windows")]
fn configure_profile(
    builder: ShellWindowBuilder<'_>,
    app_data_dir: PathBuf,
) -> Result<ShellWindowBuilder<'_>, Box<dyn Error>> {
    let version = tauri::webview_version().map_err(|error| {
        std::io::Error::other(format!(
            "Cannot detect WebView2 Runtime. Install Microsoft Edge WebView2 Runtime 101 or newer: {error}"
        ))
    })?;
    let components = version
        .split('.')
        .map(str::parse::<u32>)
        .collect::<Result<Vec<_>, _>>()
        .map_err(|_| std::io::Error::other("Cannot verify WebView2 Runtime version"))?;
    if components.len() != 4 {
        return Err(std::io::Error::other("Cannot verify WebView2 Runtime version").into());
    }
    if components[0] < 101 {
        return Err(std::io::Error::other(
            "Muse Hub requires Microsoft Edge WebView2 Runtime 101 or newer for persistent profiles",
        )
        .into());
    }

    let data_directory = app_data_dir.join("webview");
    fs::create_dir_all(&data_directory)?;
    // Stable UUID for the single default account; never regenerate at startup.
    let profile_identifier = [
        0x5b, 0x9e, 0x6a, 0x7f, 0x20, 0x32, 0x4d, 0x19, 0xa8, 0x6f, 0xd3, 0x2a, 0x6b, 0x42, 0x19,
        0xc5,
    ];
    Ok(builder
        .data_directory(data_directory)
        .profile_identifier(profile_identifier))
}

#[cfg(target_os = "linux")]
fn configure_profile(
    builder: ShellWindowBuilder<'_>,
    app_data_dir: PathBuf,
) -> Result<ShellWindowBuilder<'_>, Box<dyn Error>> {
    let data_directory = app_data_dir.join("profiles").join("default");
    fs::create_dir_all(&data_directory)?;
    Ok(builder.data_directory(data_directory))
}

fn main() {
    let result = tauri::Builder::default()
        .setup(|app| {
            let builder = WebviewWindowBuilder::new(
                app,
                "muse",
                WebviewUrl::External("https://muse.ai".parse()?),
            )
            .title("Muse Hub")
            .inner_size(1200.0, 800.0)
            .on_new_window(|_, _| tauri::webview::NewWindowResponse::Deny);

            configure_profile(builder, app.path().app_local_data_dir()?)?.build()?;
            Ok(())
        })
        .run(tauri::generate_context!());

    if let Err(error) = result {
        eprintln!("Muse Hub could not start: {error}");
        std::process::exit(1);
    }
}
