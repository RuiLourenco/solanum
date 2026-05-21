use super::DesktopIntegration;
use notify_rust::Notification;
use std::fs;
use std::path::PathBuf;

pub struct LinuxIntegration;

impl LinuxIntegration {
    pub fn new() -> Self {
        Self
    }

    fn get_waybar_path() -> PathBuf {
        let runtime_dir = std::env::var("XDG_RUNTIME_DIR")
            .map(PathBuf::from)
            .unwrap_or_else(|_| PathBuf::from("/tmp"));
        let solanum_dir = runtime_dir.join("solanum");
        if !solanum_dir.exists() {
            let _ = fs::create_dir_all(&solanum_dir);
        }
        solanum_dir.join("waybar.json")
    }
}

impl DesktopIntegration for LinuxIntegration {
    fn initialize_status(&self) {
        self.update_status_bar("idle", "", "", 0);
    }

    fn send_toast(&self, title: &str, body: &str) {
        let _ = Notification::new()
            .summary(title)
            .body(body)
            .appname("Solanum")
            .icon("dialog-information")
            .show();
    }

    fn update_status_bar(&self, status: &str, task_name: &str, _tag: &str, elapsed: i64) {
        let text = match status {
            "idle" | "completed" => "Ready".to_string(),
            "paused" => format!("Paused: {}", task_name),
            "focus_finished" => format!("Focus Done! Click for Break ({})", task_name),
            "break_finished" => format!("Break Done! Click to Resume ({})", task_name),
            "running" | "break" => {
                let mins = elapsed / 60;
                let secs = elapsed % 60;
                let time_str = format!("{:02}:{:02}", mins, secs);

                if status == "break" {
                    format!("{} Break ({})", time_str, task_name)
                } else {
                    format!("{} ACTIVE - {}", time_str, task_name)
                }
            }
            _ => "Ready".to_string(),
        };

        let waybar_json = serde_json::json!({ "text": text, "alt": status, "class": status });
        let _ = fs::write(Self::get_waybar_path(), waybar_json.to_string());
    }
}
