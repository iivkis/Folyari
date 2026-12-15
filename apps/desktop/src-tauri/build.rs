fn main() {
    tauri_build::try_build(
        tauri_build::Attributes::new().app_manifest(
            tauri_build::AppManifest::new().commands(&["foundation_status", "confirm_smoke", "initialize_session", "end_session", "session_active", "close_app", "atlas_snapshot", "atlas_control"]),
        ),
    )
    .expect("Tauri build setup failed");
}
