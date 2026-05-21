// src/os/mod.rs
#[cfg(target_os = "linux")]
pub mod linux;

#[cfg(target_os = "windows")]
pub mod windows;

pub trait DesktopIntegration {
    fn initialize_status(&self);
    fn send_toast(&self, title: &str, body: &str);
    fn update_status_bar(&self, status: &str, task_name: &str, _tag: &str, elapsed: i64);
}
#[cfg(target_os = "linux")]
pub use linux::LinuxIntegration as SystemIntegration;

#[cfg(target_os = "windows")]
pub use windows::WindowsIntegration as SystemIntegration;
