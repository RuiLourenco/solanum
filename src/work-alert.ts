import { emit } from "@tauri-apps/api/event";
import { getCurrentWindow } from "@tauri-apps/api/window";

// Extend focus by N minutes, then dismiss the alert.
async function extendFocus(minutes: number) {
  await emit("ipc-delay-break", minutes);
  await getCurrentWindow().hide();
}

// Primary "Extend" button — uses its own data-minutes as the default (5).
const delayBtn = document.getElementById("delay-btn");
delayBtn?.addEventListener("click", () => {
  extendFocus(Number(delayBtn.dataset.minutes) || 5);
});

// Chevron toggles the preset popover.
const presetMenu = document.getElementById("preset-menu");
const moreBtn = document.getElementById("delay-more-btn");
function setMenuOpen(open: boolean) {
  presetMenu?.classList.toggle("active", open);
  if (moreBtn) moreBtn.textContent = open ? "▴" : "▾";
}
moreBtn?.addEventListener("click", (e) => {
  e.stopPropagation();
  setMenuOpen(!presetMenu?.classList.contains("active"));
});

// Each preset extends by its own amount.
document.querySelectorAll<HTMLElement>("#preset-menu .menu-item").forEach((item) => {
  item.addEventListener("click", () => extendFocus(Number(item.dataset.minutes)));
});

// Clicking the dimmed backdrop (outside the extend control) just closes the menu.
document.addEventListener("click", (e) => {
  const group = document.querySelector(".extend-group");
  if (group && !group.contains(e.target as Node)) setMenuOpen(false);
});

document.getElementById("break-btn")?.addEventListener("click", async () => {
  await emit("ipc-start-break");
  await getCurrentWindow().hide();
});

document.getElementById("stop-btn")?.addEventListener("click", async () => {
  await emit("ipc-stop");
  await getCurrentWindow().hide();
});

// Force focus back if the user tries to click away — the alert demands a decision.
getCurrentWindow().listen("tauri://blur", async () => {
  await getCurrentWindow().setFocus();
});
