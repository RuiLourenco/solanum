use std::fs;
use std::io::{Read, Write};
use std::os::unix::net::{UnixListener, UnixStream};
use std::thread;
use tauri::{AppHandle, Emitter, Manager};

const SOCKET_PATH: &str = "/tmp/solanum.sock";

pub fn send_message(msg: &str) {
    if let Ok(mut stream) = UnixStream::connect(SOCKET_PATH) {
        let _ = stream.write_all(msg.as_bytes());
    } else {
        eprintln!("Daemon not running.");
    }
}

pub fn start_listener(app: AppHandle) {
    if fs::metadata(SOCKET_PATH).is_ok() {
        let _ = fs::remove_file(SOCKET_PATH);
    }

    let listener = UnixListener::bind(SOCKET_PATH).expect("Failed to bind IPC socket");

    thread::spawn(move || {
        for stream in listener.incoming() {
            match stream {
                Ok(mut stream) => {
                    let mut buffer = String::new();
                    if stream.read_to_string(&mut buffer).is_ok() {
                        handle_command(&app, buffer.trim());
                    }
                }
                Err(err) => eprintln!("IPC Error: {}", err),
            }
        }
    });
}

fn handle_command(app: &AppHandle, cmd: &str) {
    match cmd {
        "NEW" => {
            if let Some(window) = app.get_webview_window("main") {
                window.show().unwrap();
                window.set_focus().unwrap();
            }
        }
        "TOGGLE" => {
            app.emit("ipc-toggle", ()).unwrap();
        }
        "STOP" => {
            app.emit("ipc-stop", ()).unwrap();
        }
        "BREAK" => {
            app.emit("ipc-break", ()).unwrap();
        }
        "HISTORY" => {
            if let Some(window) = app.get_webview_window("history") {
                window.show().unwrap();
                window.set_focus().unwrap();
            } else {
                eprintln!(
                    "--> IPC ERROR: Could not find the 'history' window. Check capabilities!"
                );
            }
        }
        "STATS" => {
            if let Some(window) = app.get_webview_window("stats") {
                window.show().unwrap();
                window.set_focus().unwrap();
            } else {
                eprintln!("--> IPC ERROR: Could not find the 'stats' window. Check capabilities!");
            }
        }
        _ => {}
    }
}
