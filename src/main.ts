import { invoke } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window"; // Add this
import { LogicalSize } from "@tauri-apps/api/dpi"; // <-- Add this import


const form = document.getElementById("timer-form") as HTMLFormElement;
const nameInput = document.getElementById("task-name") as HTMLInputElement;

// Chosen focus length; the plain Start button / Enter use the 25 min default.
let selectedMinutes = 25;

form.addEventListener("submit", async (e) => {
  e.preventDefault();

  const name = nameInput.value.trim();
  const tag = tagInput.value.trim();

  if (name && tag) {
    try {
      // Send the data to the Rust daemon
      await invoke("submit_new_timer", { name, tag, workMinutes: selectedMinutes });

      // Clear the inputs for the next time you trigger the shortcut
      nameInput.value = "";
      tagInput.value = "";
      if (customInput) customInput.value = "";
      setSelectedMinutes(25); // reset to default (label + value) for the next session
    } catch (error) {
      console.error("Failed to start timer:", error);
    }
  }
});

// --- START DURATION SPLIT BUTTON ---
const durationMenu = document.getElementById("duration-menu");
const durationMoreBtn = document.getElementById("duration-more-btn");

// Keep the chevron pointing toward where the menu will go: up when open, down when closed.
function setDurationMenuOpen(open: boolean) {
  durationMenu?.classList.toggle("active", open);
  if (durationMoreBtn) durationMoreBtn.textContent = open ? "▴" : "▾";
}

durationMoreBtn?.addEventListener("click", (e) => {
  e.preventDefault();
  e.stopPropagation();
  setDurationMenuOpen(!durationMenu?.classList.contains("active"));
});
// Selecting a duration just arms the Start button (which is what actually starts the timer).
const startBtn = document.getElementById("start-btn");
function setSelectedMinutes(mins: number) {
  selectedMinutes = mins;
  if (startBtn) startBtn.textContent = `Start · ${mins}m`;
}

// Picking a preset updates the Start button label and closes the menu.
document.querySelectorAll<HTMLElement>("#duration-menu .menu-item").forEach((item) => {
  item.addEventListener("click", () => {
    setSelectedMinutes(Number(item.dataset.minutes) || 25);
    setDurationMenuOpen(false);
  });
});
// Custom duration: typing minutes live-updates the Start button (empty falls back to 25).
const customInput = document.getElementById("custom-minutes") as HTMLInputElement | null;
customInput?.addEventListener("input", () => {
  const val = Number(customInput.value);
  setSelectedMinutes(val > 0 ? val : 25);
});
// Close the duration menu when clicking outside the split button or the menu itself.
document.addEventListener("click", (e) => {
  const target = e.target as Node;
  const inGroup = document.querySelector(".start-group")?.contains(target);
  const inMenu = durationMenu?.contains(target);
  if (!inGroup && !inMenu) setDurationMenuOpen(false);
});

// Allow hitting Escape to hide the window without starting a timer
// Reliable Escape Hatch
document.addEventListener("keydown", async (e) => {
  const isInput = document.activeElement?.tagName === "INPUT";

  // Always close on Escape. Only close on 'q' if we aren't typing in a box!
  if (e.key === "Escape" || (e.key.toLowerCase() === "q" && !isInput)) {
    await getCurrentWindow().hide();
  }
});


// --- DYNAMIC WINDOW RESIZING (DEBUG EDITION) ---
const updateWindowSize = async () => {
  try {
    const container = document.querySelector('.container') as HTMLElement;
    if (!container) return;

    const contentHeight = container.offsetHeight;
    const requestedHeight = contentHeight + 40; 
    
    console.log(`%c[DEBUG] 1. Container says it needs: ${contentHeight}px`, "color: #a6e3a1; font-weight: bold;");
    console.log(`%c[DEBUG] 2. Asking Tauri for: 350x${requestedHeight}`, "color: #89b4fa; font-weight: bold;");

    const win = getCurrentWindow();
    
    // Tauri v2 uses outerSize() and innerSize(), NOT getSize()!
    const sizeBefore = await win.outerSize();
    console.log(`[DEBUG] 3. OS currently reports window size as: ${sizeBefore.width}x${sizeBefore.height} (Physical Pixels)`);

    // Do the resize!
    await win.setSize(new LogicalSize(350, requestedHeight));

    // Wait a split second, then interrogate the OS again
    setTimeout(async () => {
      const sizeAfter = await win.outerSize();
      console.log(`[DEBUG] 4. OS reports NEW size as: ${sizeAfter.width}x${sizeAfter.height} (Physical Pixels)`);
      
      // Calculate logical height (account for display scaling, e.g., 1.5x on high-res screens)
      const scaleFactor = await win.scaleFactor();
      const logicalHeightAfter = sizeAfter.height / scaleFactor;

      if (Math.abs(logicalHeightAfter - requestedHeight) > 2) {
        console.error(`%c[🚨 WM HIJACK] We asked for ${requestedHeight}px, but the OS forced it to ${logicalHeightAfter}px!`, "color: #f38ba8; font-size: 14px; font-weight: bold;");
      } else {
        console.log("%c[SUCCESS] Tauri obeyed the command!", "color: #a6e3a1; font-weight: bold;");
      }
    }, 150);

  } catch (err) {
    console.error("--> [🚨 ERROR] RESIZE FAILED:", err);
  }
};

const container = document.querySelector('.container');
if (container) {
  const resizeObserver = new ResizeObserver(() => requestAnimationFrame(updateWindowSize));
  resizeObserver.observe(container);
}
window.addEventListener('DOMContentLoaded', updateWindowSize);


import { listen } from "@tauri-apps/api/event"; // <-- Make sure this is imported at the top!

// --- CUSTOM AUTOCOMPLETE LOGIC ---
const tagInput = document.getElementById("tag-input") as HTMLInputElement;
const customTagList = document.getElementById("custom-tag-list") as HTMLUListElement;

let availableTags: string[] = [];

// 1. Fetch tags from Rust and save them to memory
async function loadTags() {
  try {
    availableTags = await invoke("get_tags");
  } catch (e) {
    console.error("Failed to load tags", e);
  }
}

// 2. Filter the tags based on what the user is typing
function renderSuggestions(filterText: string = "") {
  const lowerFilter = filterText.toLowerCase();
  const filtered = availableTags.filter(t => t.toLowerCase().includes(lowerFilter));

  if (filtered.length === 0) {
    customTagList.classList.remove("active");
    return;
  }

  // Populate the list
  customTagList.innerHTML = filtered.map(t => `<li>${t}</li>`).join("");
  customTagList.classList.add("active");

  // Allow clicking a tag to select it
  customTagList.querySelectorAll("li").forEach(li => {
    li.addEventListener("click", () => {
      tagInput.value = li.textContent || "";
      customTagList.classList.remove("active");
      tagInput.focus(); // Keep focus so they can hit Enter!
    });
  });
}

// Listeners to trigger the dropdown
if (tagInput && customTagList) {
  tagInput.addEventListener("input", () => renderSuggestions(tagInput.value));
  tagInput.addEventListener("focus", () => renderSuggestions(tagInput.value));

  // Hide the dropdown if you click somewhere else
  document.addEventListener("click", (e) => {
    if (!tagInput.contains(e.target as Node) && !customTagList.contains(e.target as Node)) {
      customTagList.classList.remove("active");
    }
  });
}
// Dragging the window (via data-tauri-drag-region) hands control to the WM, which on
// Linux/WebKitGTK fires a blur. Track an in-progress drag so it doesn't hide mid-drag.
let draggingWindow = false;
document.addEventListener("mousedown", (e) => {
  if ((e.target as HTMLElement).closest("[data-tauri-drag-region]")) {
    draggingWindow = true;
  }
});
window.addEventListener("mouseup", () => { draggingWindow = false; });
// The move loop can swallow the mouseup, so also clear the flag when focus returns.
getCurrentWindow().listen("tauri://focus", () => { draggingWindow = false; });

// Hide the window the moment it loses focus
getCurrentWindow().listen("tauri://blur", async () => {
  if (draggingWindow) return; // keep it visible while the user is dragging it
  setDurationMenuOpen(false); // don't reopen with a stale menu
  await getCurrentWindow().hide();
});

loadTags();
listen("refresh-history", loadTags);
// ---------------------------------
