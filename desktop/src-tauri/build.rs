fn main() {
    tauri_build::try_build(tauri_build::Attributes::new().app_manifest(
        tauri_build::AppManifest::new().commands(&[
            "list_accounts",
            "create_account",
            "rename_account",
            "archive_account",
            "restore_account",
            "open_account",
            "close_account",
            "close_all_accounts",
        ]),
    ))
    .expect("failed to generate dashboard command permissions");
}
