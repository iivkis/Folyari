#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use folyari::{Foundation, session::DemoSession};
use serde::Serialize;
use std::{sync::Mutex, time::Instant};
use tauri::{AppHandle, State};

const VERSION: &str = env!("CARGO_PKG_VERSION");
struct Runtime {
    model: Mutex<(Foundation, Instant)>,
    session: Mutex<DemoSession>,
    smoke_test: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct FoundationStatus {
    version: &'static str,
    elapsed_millis: u64,
    smoke_test: bool,
}

#[tauri::command]
fn foundation_status(state: State<'_, Runtime>) -> Result<FoundationStatus, &'static str> {
    let mut model = state.model.lock().map_err(|_| "Runtime unavailable")?;
    let now = Instant::now();
    let delta = now.duration_since(model.1);
    model.0.advance(delta);
    model.1 = now;
    Ok(FoundationStatus {
        version: VERSION,
        elapsed_millis: model.0.elapsed_millis().min(9_007_199_254_740_991),
        smoke_test: state.smoke_test,
    })
}

#[tauri::command]
fn initialize_session(state: State<'_, Runtime>, operator_id: String, access_key: String) -> Result<bool, &'static str> {
    let mut session = state.session.lock().map_err(|_| "Session unavailable")?;
    Ok(session.initialize(&operator_id, &access_key))
}

#[tauri::command]
fn end_session(state: State<'_, Runtime>) -> Result<(), &'static str> {
    state.session.lock().map_err(|_| "Session unavailable")?.end();
    Ok(())
}

#[tauri::command]
fn session_active(state: State<'_, Runtime>) -> Result<bool, &'static str> {
    Ok(state.session.lock().map_err(|_| "Session unavailable")?.active())
}

#[tauri::command]
fn close_app(app: AppHandle) {
    app.exit(0);
}

fn validate_smoke(enabled: bool, version: &str) -> Result<(), &'static str> {
    if !enabled || version != VERSION {
        return Err("Invalid smoke receipt");
    }
    Ok(())
}

#[tauri::command]
fn confirm_smoke(app: AppHandle, state: State<'_, Runtime>, version: String) -> Result<(), &'static str> {
    validate_smoke(state.smoke_test, &version)?;
    // A distinct exit code distinguishes a verified receipt from a normal close.
    app.exit(42);
    Ok(())
}

fn main() {
    let smoke_test = std::env::args_os().skip(1).any(|arg| arg == "--foundation-smoke");
    tauri::Builder::default()
        .manage(Runtime { model: Mutex::new((Foundation::default(), Instant::now())), smoke_test, session: Mutex::new(DemoSession::default()) })
        .invoke_handler(tauri::generate_handler![foundation_status, confirm_smoke, initialize_session, end_session, session_active, close_app])
        .run(tauri::generate_context!())
        .expect("Desktop runtime failed");
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn smoke_receipt_only_accepted_in_explicit_test_mode() {
        assert!(validate_smoke(false, VERSION).is_err());
        assert!(validate_smoke(true, "invalid").is_err());
        assert!(validate_smoke(true, VERSION).is_ok());
    }
}
