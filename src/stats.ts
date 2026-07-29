import { invoke } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { listen } from "@tauri-apps/api/event"; // <-- Import listen

// --- Interfaces ---
interface TagStat { tag: string; total_seconds: number; }

// --- Global Window Controls ---
document.addEventListener("keydown", async (e) => {
  const isInput = document.activeElement?.tagName === "INPUT";

  // Always close on Escape. Only close on 'q' if we aren't typing in a box!
  if (e.key === "Escape" || (e.key.toLowerCase() === "q" && !isInput)) {
    await getCurrentWindow().hide();
  }
});

// --- Menu & View Toggle Logic ---
const menuToggle = document.getElementById("menu-toggle");
const dropdownMenu = document.getElementById("dropdown-menu");
const menuItems = document.querySelectorAll(".menu-item");
const viewSections = document.querySelectorAll(".view-section");
const viewTitle = document.getElementById("view-title");

// Toggle the burger menu
menuToggle?.addEventListener("click", () => {
  dropdownMenu?.classList.toggle("active");
});

// Hide menu if you click anywhere else
document.addEventListener("click", (e) => {
  if (!menuToggle?.contains(e.target as Node) && !dropdownMenu?.contains(e.target as Node)) {
    dropdownMenu?.classList.remove("active");
  }
});

// Switch Views
menuItems.forEach(item => {
  item.addEventListener("click", (e) => {
    const targetView = (e.target as HTMLElement).getAttribute("data-view");
    
    // Update active styling on the dropdown text
    menuItems.forEach(btn => btn.classList.remove("active"));
    (e.target as HTMLElement).classList.add("active");
    
    // Hide all sections, then show the target one
    viewSections.forEach(section => {
      section.classList.remove("active");
      if (section.id === `view-${targetView}`) {
        section.classList.add("active");
      }
    });

    // Update the main Header text
    if (viewTitle) {
      viewTitle.textContent = targetView === "today" ? "TODAY" : "ALL TIME";
    }

    // Close the dropdown
    dropdownMenu?.classList.remove("active");
  });
});

// --- Formatters ---

// Used for the all-time bar chart (e.g., "1.5h")
function formatHours(totalSeconds: number): string {
  const hours = (totalSeconds / 3600).toFixed(1);
  return `${hours}h`;
}

// Used for the today view (e.g., "1h 30m" or "45m")
function formatTime(totalSeconds: number): string {
  const h = Math.floor(totalSeconds / 3600);
  const m = Math.floor((totalSeconds % 3600) / 60);
  if (h > 0) return `${h}h ${m}m`;
  return `${m}m`;
}

// --- Data Loaders ---

// 1. Load ALL TIME Stats
async function renderChart() {
  const container = document.getElementById("chart");
  if (!container) return;

  try {
    const stats: TagStat[] = await invoke("get_tag_stats");
    
    if (stats.length === 0) {
      container.innerHTML = "<div style='color:#6c7086'>No data available yet.</div>";
      return;
    }

    const maxSeconds = Math.max(...stats.map(s => s.total_seconds));
    
    container.innerHTML = stats.map(stat => {
      const percentage = Math.max((stat.total_seconds / maxSeconds) * 100, 1); 
      return `
        <div class="bar-row">
          <div class="bar-label" title="${stat.tag}">${stat.tag || "Uncategorized"}</div>
          <div class="bar-track">
            <div class="bar-fill" style="width: ${percentage}%;"></div>
          </div>
          <div class="bar-value">${formatHours(stat.total_seconds)}</div>
        </div>
      `;
    }).join("");

  } catch (error) {
    console.error("Failed to load stats:", error);
    container.innerHTML = "<div style='color:#f38ba8'>Error loading analytics.</div>";
  }
}

// 2. Load TODAY Stats
async function loadTodayStats() {
  try {
    const data: any = await invoke("get_today_stats");
    
    document.getElementById("today-focus")!.textContent = formatTime(data.focus_time);
    document.getElementById("today-break")!.textContent = formatTime(data.break_time);

    const taskContainer = document.getElementById("today-tasks");
    if (taskContainer) {
      if (data.tasks.length === 0) {
        taskContainer.innerHTML = `<div id="loading-trigger">No tasks logged yet today!</div>`;
        return;
      }

      taskContainer.innerHTML = data.tasks.map((task: any) => `
        <div class="session-card">
          <div class="task-details">
            <div class="badge-group">
              <span class="tag-badge">${task.tag}</span>
              <span class="status-badge status-${task.status}">${task.status.replace('_', ' ')}</span>
            </div>
            <div class="task-title" title="${task.name}">${task.name}</div>
          </div>
          <div class="time-col">
            <span class="time-label">Focus</span>
            <span class="time-val">${formatTime(task.total_focus)}</span>
          </div>
        </div>
      `).join("");
    }
  } catch (error) {
    console.error("Failed to load today's stats", error);
  }
}

// --- Refresh Logic ---
async function refreshStats() {
  await loadTodayStats();
  await renderChart();
}

// Dragging the window (via data-tauri-drag-region) hands control to the WM, which fires a
// tauri://blur that would otherwise auto-hide the window mid-drag. That blur lands within a
// few ms of the mousedown on a drag region, whereas a real "click away" blur comes much
// later, so we only suppress the hide for blurs that immediately follow a drag grab.
let dragGrabAt = 0;
document.addEventListener("mousedown", (e) => {
  if ((e.target as HTMLElement).closest("[data-tauri-drag-region]")) {
    dragGrabAt = performance.now();
  }
}, true);

// Hide the window the moment it loses focus
getCurrentWindow().listen("tauri://blur", async () => {
  if (performance.now() - dragGrabAt < 500) return; // blur was caused by starting a drag
  await getCurrentWindow().hide();
});

// Listen for the same event that updates the history list
listen("refresh-history", () => {
  // Only refresh if the window is currently visible to save resources
  getCurrentWindow().isVisible().then(visible => {
    if (visible) {
      refreshStats();
    }
  });
});

// Also refresh when the window gains focus (e.g., when unhidden via the IPC "STATS" command)
getCurrentWindow().onFocusChanged(({ payload: focused }) => {
  if (focused) {
    refreshStats();
  }
});

// Initial boot load
refreshStats();
