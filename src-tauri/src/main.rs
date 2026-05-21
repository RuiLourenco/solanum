// src-tauri/src/main.rs
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

// Import the modules from our own library crate
use solanium_app_lib::cli::{Cli, RunMode};
use solanium_app_lib::ipc;

fn main() {
    // Determine if we are acting as a CLI messenger or the background daemon
    match Cli::get_mode() {
        RunMode::Client(cmd) => {
            // Beam the command to the running daemon and exit
            ipc::send_message(&cmd);
            std::process::exit(0);
        }
        RunMode::Daemon => {
            // Boot up the actual Tauri application
            solanium_app_lib::run();
        }
    }
}
