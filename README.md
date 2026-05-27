# 🍅 Solanum

A hyper-minimalist, keyboard-driven Pomodoro and time-tracking daemon built with [Tauri v2](https://v2.tauri.app/). 

Solanum is designed specifically for Linux tiling window managers and keyboard-centric workflows. Instead of living as a persistent window taking up screen real estate, it runs as an invisible background daemon. You interact with it entirely through lightweight CLI commands (via IPC) that summon beautiful, floating Catppuccin-themed overlay windows exactly when you need them.

## ✨ Features

* **Daemonized Architecture:** Runs quietly in the background. Trigger actions, check stats, or start timers via instant IPC CLI commands (perfect for binding to `sxhkd` or your window manager's hotkeys).
* **Wayland & Tiling WM Native:** Uses transparent window buffers ("Ghost Space") to bypass strict minimum-size rendering rules in compositors, allowing for a perfectly shrink-wrapped, floating UI.
* **Frictionless Tracking:** Just type a tag and hit enter. Solanum automatically handles focus intervals, breaks, and extensions.
* **Deep Analytics:** Dual-view "Today" and "All Time" dashboards with animated bar charts and granular focus/break time breakdowns.
* **Catppuccin Aesthetics:** Fully styled with the Catppuccin (Mocha) palette, including dynamic UI reshaping, custom webkit scrollbars, and seamless autocomplete dropdowns.
* **Zero Framework Frontend:** Built with raw HTML, CSS, and TypeScript for absolute maximum performance and zero bloat.
* **Local First:** All data is stored privately on your machine via SQLite (`~/.local/share/solanium/solanium.sqlite`).

## 🚀 Installation & Development

### Prerequisites
* Rust & Cargo
* Node.js & npm
* Linux build dependencies for Tauri (WebKitGTK, etc.)

### Build from Source
1. Clone the repository:

        git clone https://github.com/yourusername/solanum.git
        cd solanum

2. Install frontend dependencies:

        npm install

3. Run in development mode:

        npm run tauri dev

4. Build for release:

        npm run tauri build

## 🎮 Usage & CLI Commands

Solanum uses Unix domain sockets (`/tmp/solanum.sock`) to communicate with the background daemon. You can control the entire application by passing these commands to the executable:

| Command | Action |
| :--- | :--- |
| `solanum NEW` | Opens the floating quick-launcher to start a new task. |
| `solanum TOGGLE` | Plays/Pauses the currently active timer. |
| `solanum STOP` | Completes the active task and saves it to the ledger. |
| `solanum BREAK` | Triggers a break interval for the current session. |
| `solanum HISTORY` | Opens the ledger showing all completed tasks. |
| `solanum STATS` | Opens the analytics dashboard (Today & All-Time). |

*Pro Tip: Bind `solanum NEW` to a keyboard shortcut (e.g., `Super + T`) for instant access without ever leaving your terminal or editor.*

## 🏗️ Architecture

* **Backend:** Rust, leveraging `rusqlite` for state persistence and native Unix sockets for the IPC server.
* **Frontend:** Vanilla TypeScript and CSS. No React, no Vue, just raw DOM manipulation for instant startup times.
* **State Management:** The Rust backend acts as the single source of truth. The frontend strictly pulls state via Tauri IPC commands (`invoke`).

## 🤝 Contributing
Contributions, issues, and feature requests are welcome! Feel free to check the issues page.

## 📝 License
This project is open-source and available under the MIT License.
