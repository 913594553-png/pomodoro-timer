use serde::{Deserialize, Serialize};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager};

static IS_RUNNING: AtomicBool = AtomicBool::new(false);
static IS_PAUSED: AtomicBool = AtomicBool::new(false);
static TIME_REMAINING: AtomicU64 = AtomicU64::new(25 * 60);
static CURRENT_MODE: AtomicU64 = AtomicU64::new(0);
static COMPLETED_SESSIONS: AtomicU64 = AtomicU64::new(0);

#[derive(Clone, Serialize, Deserialize)]
pub struct TimerState {
    pub time_remaining: u64,
    pub is_running: bool,
    pub is_paused: bool,
    pub mode: String,
}

fn get_duration_for_mode(mode: u64) -> u64 {
    match mode {
        0 => 25 * 60,
        1 => 5 * 60,
        2 => 15 * 60,
        _ => 25 * 60,
    }
}

fn get_mode_label(mode: u64) -> &'static str {
    match mode {
        0 => "work",
        1 => "shortBreak",
        2 => "longBreak",
        _ => "work",
    }
}

#[tauri::command]
fn start_timer(app: AppHandle) {
    if IS_RUNNING.load(Ordering::SeqCst) && !IS_PAUSED.load(Ordering::SeqCst) {
        return;
    }

    if IS_PAUSED.load(Ordering::SeqCst) {
        IS_PAUSED.store(false, Ordering::SeqCst);
        return;
    }

    IS_RUNNING.store(true, Ordering::SeqCst);
    IS_PAUSED.store(false, Ordering::SeqCst);

    let app_clone = app.clone();

    std::thread::spawn(move || {
        let mode = CURRENT_MODE.load(Ordering::SeqCst);

        loop {
            std::thread::sleep(Duration::from_secs(1));

            if !IS_RUNNING.load(Ordering::SeqCst) {
                break;
            }

            if IS_PAUSED.load(Ordering::SeqCst) {
                continue;
            }

            let remaining = TIME_REMAINING.fetch_sub(1, Ordering::SeqCst);
            let new_time = remaining.saturating_sub(1);
            let _ = app_clone.emit("tick", new_time);

            if new_time == 0 {
                IS_RUNNING.store(false, Ordering::SeqCst);

                let _ = app_clone.emit("timer-complete", get_mode_label(mode));

                if mode == 0 {
                    let sessions = COMPLETED_SESSIONS.fetch_add(1, Ordering::SeqCst) + 1;
                    let _ = app_clone.emit("session-completed", sessions);
                }

                let next_mode = match mode {
                    0 => {
                        let sessions = COMPLETED_SESSIONS.load(Ordering::SeqCst);
                        if sessions > 0 && sessions % 4 == 0 {
                            2u64
                        } else {
                            1u64
                        }
                    }
                    _ => 0u64,
                };

                CURRENT_MODE.store(next_mode, Ordering::SeqCst);
                TIME_REMAINING.store(get_duration_for_mode(next_mode), Ordering::SeqCst);
                let _ = app_clone.emit("mode-changed", get_mode_label(next_mode));
                let _ = app_clone.emit("tick", get_duration_for_mode(next_mode));
                break;
            }
        }
    });
}

#[tauri::command]
fn pause_timer() {
    IS_PAUSED.store(true, Ordering::SeqCst);
}

#[tauri::command]
fn reset_timer() {
    IS_RUNNING.store(false, Ordering::SeqCst);
    IS_PAUSED.store(false, Ordering::SeqCst);
    let mode = CURRENT_MODE.load(Ordering::SeqCst);
    TIME_REMAINING.store(get_duration_for_mode(mode), Ordering::SeqCst);
}

#[tauri::command]
fn skip_to_mode(app: AppHandle, mode: String) {
    IS_RUNNING.store(false, Ordering::SeqCst);
    IS_PAUSED.store(false, Ordering::SeqCst);

    let mode_num = match mode.as_str() {
        "work" => 0,
        "shortBreak" => 1,
        "longBreak" => 2,
        _ => 0,
    };

    CURRENT_MODE.store(mode_num, Ordering::SeqCst);
    TIME_REMAINING.store(get_duration_for_mode(mode_num), Ordering::SeqCst);

    let _ = app.emit("mode-changed", get_mode_label(mode_num));
    let _ = app.emit("tick", get_duration_for_mode(mode_num));
}

#[tauri::command]
fn get_timer_state() -> TimerState {
    TimerState {
        time_remaining: TIME_REMAINING.load(Ordering::SeqCst),
        is_running: IS_RUNNING.load(Ordering::SeqCst),
        is_paused: IS_PAUSED.load(Ordering::SeqCst),
        mode: get_mode_label(CURRENT_MODE.load(Ordering::SeqCst)).to_string(),
    }
}

#[tauri::command]
fn show_notification(app: AppHandle, title: String, body: String) {
    if let Some(_window) = app.get_webview_window("main") {
        let _ = _window;
    }

    use tauri_plugin_notification::NotificationExt;
    let _ = app.notification()
        .builder()
        .title(&title)
        .body(&body)
        .show();
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    env_logger::init();
    log::info!("Starting Pomodoro Timer application");

    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_notification::init())
        .invoke_handler(tauri::generate_handler![
            start_timer,
            pause_timer,
            reset_timer,
            skip_to_mode,
            get_timer_state,
            show_notification
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}