pub mod cli;
pub mod db;
pub mod ipc;
pub mod os;
pub mod timer;

use os::{DesktopIntegration, SystemIntegration};
use rusqlite::Connection;
use std::sync::Mutex;
use tauri::{Emitter, Listener, Manager, WebviewWindow, WindowEvent};
use timer::CachedTimer;

pub struct AppState {
    pub db: Mutex<Connection>,
    pub os: SystemIntegration,
    pub cache: Mutex<Option<CachedTimer>>,
}

fn sync_cache(state: &AppState) {
    let conn = state.db.lock().unwrap();
    let mut cache = state.cache.lock().unwrap();
    *cache = timer::get_cache_state(&conn).unwrap_or(None);
}

// Helper to center windows on the monitor but offset them slightly upwards
fn show_at_visual_center(w: &WebviewWindow) {
    if let Ok(Some(monitor)) = w.current_monitor() {
        let m_size = monitor.size();
        if let Ok(w_size) = w.outer_size() {
            let x = (m_size.width as i32 - w_size.width as i32) / 2;
            // Subtracting 1/10th of screen height moves it beautifully into the upper focal plane
            let y =
                ((m_size.height as i32 - w_size.height as i32) / 2) - (m_size.height as i32 / 10);
            let _ = w.set_position(tauri::Position::Physical(tauri::PhysicalPosition::new(
                x, y,
            )));
        }
    }
    w.show().unwrap();
    w.set_focus().unwrap();
}

#[derive(serde::Serialize)]
struct HistoryRecord {
    id: String,
    name: String,
    tag: String,
    status: String,
    start_time: i64,
    focus_seconds: i64,
    break_seconds: i64,
}

#[derive(Clone, serde::Serialize)]
struct TickPayload {
    id: String,
    status: String,
    focus_elapsed: i64,
    break_elapsed: i64,
}
#[tauri::command]
fn get_today_stats(
    state: tauri::State<crate::AppState>,
) -> Result<crate::timer::TodayStats, String> {
    let conn = state.db.lock().unwrap();
    crate::timer::get_today_stats(&conn).map_err(|e| e.to_string())
}
#[tauri::command]
fn fetch_history(limit: u32, offset: u32, state: tauri::State<AppState>) -> Vec<HistoryRecord> {
    let conn = state.db.lock().unwrap();
    let mut stmt = conn.prepare(
        "SELECT 
            s.id, s.name, s.tag, s.status, s.created_at,
            COALESCE((SELECT SUM(IFNULL(end_time, CAST(strftime('%s', 'now') AS INTEGER)) - start_time) FROM session_intervals WHERE session_id = s.id AND interval_type = 'focus'), 0) as focus_sec,
            COALESCE((SELECT SUM(IFNULL(end_time, CAST(strftime('%s', 'now') AS INTEGER)) - start_time) FROM session_intervals WHERE session_id = s.id AND interval_type = 'break'), 0) as break_sec
         FROM sessions s
         ORDER BY s.created_at DESC
         LIMIT ? OFFSET ?"
    ).unwrap();

    let rows = stmt
        .query_map([limit, offset], |row| {
            Ok(HistoryRecord {
                id: row.get(0)?,
                name: row.get(1)?,
                tag: row.get(2)?,
                status: row.get(3)?,
                start_time: row.get(4).unwrap_or(0),
                focus_seconds: row.get(5).unwrap_or(0),
                break_seconds: row.get(6).unwrap_or(0),
            })
        })
        .unwrap();

    rows.flatten().collect()
}

#[tauri::command]
fn get_tags(state: tauri::State<AppState>) -> Vec<String> {
    let conn = state.db.lock().unwrap();
    // Fetch unique tags, ordered alphabetically
    let mut stmt = conn
        .prepare("SELECT DISTINCT tag FROM sessions WHERE tag != '' ORDER BY tag ASC")
        .unwrap();
    let rows = stmt.query_map([], |row| row.get(0)).unwrap();
    rows.flatten().collect()
}

#[derive(serde::Serialize)]
struct TagStat {
    tag: String,
    total_seconds: i64,
}

#[tauri::command]
fn get_tag_stats(state: tauri::State<AppState>) -> Vec<TagStat> {
    let conn = state.db.lock().unwrap();
    // Aggregate total focus time per tag
    let mut stmt = conn
        .prepare(
            "SELECT s.tag, SUM(i.end_time - i.start_time) as total
         FROM sessions s
         JOIN session_intervals i ON s.id = i.session_id
         WHERE i.interval_type = 'focus' AND i.end_time IS NOT NULL
         GROUP BY s.tag
         ORDER BY total DESC",
        )
        .unwrap();

    let rows = stmt
        .query_map([], |row| {
            Ok(TagStat {
                tag: row.get(0)?,
                total_seconds: row.get(1).unwrap_or(0),
            })
        })
        .unwrap();

    rows.flatten().collect()
}

#[tauri::command]
fn delete_session(
    id: String,
    state: tauri::State<AppState>,
    app: tauri::AppHandle,
) -> Result<(), String> {
    let conn = state.db.lock().unwrap();
    let status: String = conn
        .query_row("SELECT status FROM sessions WHERE id = ?1", [&id], |row| {
            row.get(0)
        })
        .map_err(|e| e.to_string())?;
    if status != "completed" {
        return Err("Cannot delete an active session.".into());
    }
    conn.execute("DELETE FROM session_intervals WHERE session_id = ?1", [&id])
        .map_err(|e| e.to_string())?;
    conn.execute("DELETE FROM sessions WHERE id = ?1", [&id])
        .map_err(|e| e.to_string())?;
    let _ = app.emit("refresh-history", ());
    Ok(())
}

#[tauri::command]
fn submit_new_timer(
    name: &str,
    tag: &str,
    state: tauri::State<AppState>,
    window: tauri::Window,
    app: tauri::AppHandle,
) {
    {
        let conn = state.db.lock().unwrap();
        if timer::start_new(&conn, name, tag).is_ok() {
            state
                .os
                .send_toast("Solanum", &format!("Timer Started: [{}] {}", tag, name));
            window.hide().unwrap();
        }
    }
    sync_cache(&state);
    let _ = app.emit("refresh-history", ());
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            let conn = db::init().expect("Failed to initialize database");
            let os_integration = SystemIntegration::new();
            os_integration.initialize_status();

            app.manage(AppState {
                db: Mutex::new(conn),
                os: os_integration,
                cache: Mutex::new(None),
            });

            let state = app.state::<AppState>();
            sync_cache(&state);

            let ticker_os = SystemIntegration::new();
            let app_handle_clone = app.handle().clone();

            std::thread::spawn(move || {
                loop {
                    let state = app_handle_clone.state::<AppState>();
                    let cache_lock = state.cache.lock().unwrap();

                    if let Some(timer) = &*cache_lock {
                        let is_break = timer.status == "break";
                        let phase_focus = timer::get_phase_focus(timer);
                        let phase_break = timer::get_phase_break(timer);
                        let total_focus = timer::get_total_focus(timer);
                        let total_break = timer::get_total_break(timer);

                        // Limits now securely adapt to dynamic extensions
                        if is_break
                            && phase_break
                                >= (timer::DEFAULT_BREAK_DURATION + timer.break_extension)
                        {
                            drop(cache_lock);
                            app_handle_clone.emit("ipc-break-complete", ()).unwrap();
                            std::thread::sleep(std::time::Duration::from_millis(500));
                            continue;
                        } else if timer.status == "running"
                            && phase_focus >= (timer::DEFAULT_WORK_DURATION + timer.focus_extension)
                        {
                            drop(cache_lock);
                            app_handle_clone.emit("ipc-work-complete", ()).unwrap();
                            std::thread::sleep(std::time::Duration::from_millis(500));
                            continue;
                        }

                        let display_elapsed = if is_break { phase_break } else { phase_focus };
                        ticker_os.update_status_bar(
                            &timer.status,
                            &timer.name,
                            "",
                            display_elapsed,
                        );

                        let payload = TickPayload {
                            id: timer.id.clone(),
                            status: timer.status.clone(),
                            focus_elapsed: total_focus,
                            break_elapsed: total_break,
                        };
                        let _ = app_handle_clone.emit("history-tick", payload);
                    } else {
                        ticker_os.update_status_bar("idle", "", "", 0);
                    }

                    drop(cache_lock);
                    std::thread::sleep(std::time::Duration::from_millis(500));
                }
            });

            let handle = app.handle().clone();
            ipc::start_listener(handle.clone());

            let handle_clone = handle.clone();
            handle.listen("ipc-toggle", move |_| {
                let state = handle_clone.state::<AppState>();
                {
                    let conn = state.db.lock().unwrap();
                    let _ = timer::toggle_active(&conn);
                }
                sync_cache(&state);
                let _ = handle_clone.emit("refresh-history", ());
            });

            let handle_clone2 = handle.clone();
            handle.listen("ipc-stop", move |_| {
                let state = handle_clone2.state::<AppState>();
                {
                    let conn = state.db.lock().unwrap();
                    let _ = timer::stop_active(&conn);
                }
                sync_cache(&state);
                let _ = handle_clone2.emit("refresh-history", ());
            });

            let handle_clone3 = handle.clone();
            handle.listen("ipc-break", move |_| {
                let state = handle_clone3.state::<AppState>();
                {
                    let conn = state.db.lock().unwrap();
                    let _ = timer::start_break_interval(&conn);
                }
                sync_cache(&state);
                let _ = handle_clone3.emit("refresh-history", ());
            });

            let handle_work_complete = handle.clone();
            handle.listen("ipc-work-complete", move |_| {
                let state = handle_work_complete.state::<AppState>();
                {
                    let conn = state.db.lock().unwrap();
                    let _ = timer::finish_focus(&conn);
                }
                sync_cache(&state);
                let _ = handle_work_complete.emit("refresh-history", ());
                if let Some(w) = handle_work_complete.get_webview_window("work-alert") {
                    show_at_visual_center(&w); // Visual center trigger
                }
            });

            let handle_break_complete = handle.clone();
            handle.listen("ipc-break-complete", move |_| {
                let state = handle_break_complete.state::<AppState>();
                {
                    let conn = state.db.lock().unwrap();
                    let _ = timer::finish_break(&conn);
                }
                sync_cache(&state);
                let _ = handle_break_complete.emit("refresh-history", ());
                if let Some(w) = handle_break_complete.get_webview_window("break-alert") {
                    show_at_visual_center(&w); // Visual center trigger
                }
            });

            let handle_delay = handle.clone();
            handle.listen("ipc-delay-break", move |_| {
                let state = handle_delay.state::<AppState>();
                {
                    let conn = state.db.lock().unwrap();
                    let _ = timer::delay_focus(&conn);
                }
                sync_cache(&state);
                let _ = handle_delay.emit("refresh-history", ());
            });

            let handle_start_break = handle.clone();
            handle.listen("ipc-start-break", move |_| {
                let state = handle_start_break.state::<AppState>();
                {
                    let conn = state.db.lock().unwrap();
                    let _ = timer::start_break_interval(&conn);
                }
                sync_cache(&state);
                let _ = handle_start_break.emit("refresh-history", ());
            });

            // NEW: The Delay Break router
            let handle_delay_break = handle.clone();
            handle.listen("ipc-extend-break", move |_| {
                let state = handle_delay_break.state::<AppState>();
                {
                    let conn = state.db.lock().unwrap();
                    let _ = timer::delay_break(&conn);
                }
                sync_cache(&state);
                let _ = handle_delay_break.emit("refresh-history", ());
            });

            if let Some(window) = app.get_webview_window("main") {
                window.hide().unwrap();
            }

            Ok(())
        })
        .on_window_event(|window, event| match event {
            WindowEvent::CloseRequested { api, .. } => {
                window.hide().unwrap();
                api.prevent_close();
            }
            _ => {}
        })
        .invoke_handler(tauri::generate_handler![
            submit_new_timer,
            fetch_history,
            delete_session,
            get_tags,
            get_tag_stats,
            get_today_stats
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
