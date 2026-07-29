import { invoke } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { listen, emit } from "@tauri-apps/api/event";

interface HistoryRecord {
  id: string;
  name: string;
  tag: string;
  status: string;
  start_time: number;
  focus_seconds: number;
  break_seconds: number;
}

let offset = 0;
const LIMIT = 12;
let hasMore = true;
let isFetching = false;

const container = document.getElementById("history-container") as HTMLDivElement;
const trigger = document.getElementById("loading-trigger") as HTMLDivElement;

listen("refresh-history", () => {
  container.innerHTML = "";
  offset = 0;
  hasMore = true;
  isFetching = false;
  fetchRecords();
});

document.addEventListener("keydown", async (e) => {
  const isInput = document.activeElement?.tagName === "INPUT";

  // Always close on Escape. Only close on 'q' if we aren't typing in a box!
  if (e.key === "Escape" || (e.key.toLowerCase() === "q" && !isInput)) {
    await getCurrentWindow().hide();
  }
});

function formatDuration(totalSeconds: number): string {
  if (totalSeconds <= 0) return "00:00";
  const hours = Math.floor(totalSeconds / 3600);
  const minutes = Math.floor((totalSeconds % 3600) / 60);
  const seconds = totalSeconds % 60;
  return hours > 0 ? `${hours}h ${minutes}m` : `${minutes}m ${seconds}s`;
}

listen("history-tick", (event: any) => {
  const payload = event.payload;
  const card = document.querySelector(`.session-card[data-id="${payload.id}"]`);
  
  if (card) {
    const statusBadge = card.querySelector('.status-badge');
    if (statusBadge) {
      statusBadge.className = `status-badge status-${payload.status.toLowerCase()}`;
      statusBadge.textContent = payload.status;
    }
    
    const focusVal = card.querySelector('.focus-val');
    if (focusVal) focusVal.textContent = formatDuration(payload.focus_elapsed);

    const breakVal = card.querySelector('.break-val');
    if (breakVal) breakVal.textContent = formatDuration(payload.break_elapsed);
  }
});

// Updated click listener to handle both Delete and Stop actions
container.addEventListener("click", async (e) => {
  const target = e.target as HTMLElement;

  // Handle Stop Button
  const stopBtn = target.closest('.stop-btn');
  if (stopBtn) {
    // Emitting this triggers the exact same backend logic as your CLI shortcut
    await emit("ipc-stop");
    return;
  }

  // Handle Delete Button
  const delBtn = target.closest('.delete-btn') as HTMLButtonElement;
  if (delBtn) {
    const id = delBtn.dataset.id;
    if (!id) return;

    if (confirm("Delete this session permanently?")) {
      try {
        await invoke("delete_session", { id });
        delBtn.closest('.session-card')?.remove();
      } catch (err) {
        console.error("Failed to delete session", err);
        alert(err); // This will now show our backend security warning if triggered!
      }
    }
  }
});

async function fetchRecords() {
  if (!hasMore || isFetching) return;
  isFetching = true;

  try {
    const records: HistoryRecord[] = await invoke("fetch_history", { limit: LIMIT, offset });
    
    if (records.length < LIMIT) {
      hasMore = false;
      trigger.textContent = offset === 0 && records.length === 0 ? "No sessions recorded yet." : "End of history.";
    }

    records.forEach((record) => {
      const startDate = new Date(record.start_time * 1000).toLocaleString(undefined, { dateStyle: "medium", timeStyle: "short" });
      const isActive = record.status !== "completed";
      
      const card = document.createElement("div");
      card.className = "session-card";
      card.dataset.id = record.id; 
      
      // Determine which button to render
      const actionButton = isActive 
        ? `<button class="stop-btn" title="Stop Session">
             <svg width="20" height="20" viewBox="0 0 24 24" fill="currentColor">
               <rect x="6" y="6" width="12" height="12" rx="2"></rect>
             </svg>
           </button>`
        : `<button class="delete-btn" data-id="${record.id}" title="Delete session">
             <svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
               <path d="M3 6h18"></path>
               <path d="M19 6v14c0 1-1 2-2 2H7c-1 0-2-1-2-2V6"></path>
               <path d="M8 6V4c0-1 1-2 2-2h4c1 0 2 1 2 2v2"></path>
             </svg>
           </button>`;
      
      card.innerHTML = `
        <div class="task-details">
          <div class="badge-group">
            <span class="tag-badge">${escapeHtml(record.tag)}</span>
            <span class="status-badge status-${record.status.toLowerCase()}">${record.status}</span>
          </div>
          <span class="task-title" title="${escapeHtml(record.name)}">${escapeHtml(record.name)}</span>
          <span class="task-meta">Started on ${startDate}</span>
        </div>
        
        <div class="time-col">
          <span class="time-label" style="color: #89b4fa">Focus</span>
          <span class="time-val focus-val">${formatDuration(record.focus_seconds)}</span> 
        </div>

        <div class="time-col">
          <span class="time-label" style="color: #a6e3a1">Break</span>
          <span class="time-val break-val">${formatDuration(record.break_seconds)}</span>
        </div>
        
        ${actionButton}
      `;
      container.appendChild(card);
    });

    offset += LIMIT;
  } catch (error) {
    console.error("Failed to load historical segments:", error);
  } finally {
    isFetching = false;
  }
}

function escapeHtml(str: string): string {
  return str.replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;").replace(/"/g, "&quot;").replace(/'/g, "&#039;");
}

const observer = new IntersectionObserver(
  (entries) => { if (entries[0].isIntersecting && hasMore && !isFetching) fetchRecords(); },
  { rootMargin: "150px" }
);
observer.observe(trigger);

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

