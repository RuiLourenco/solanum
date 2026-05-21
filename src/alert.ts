import { emit } from "@tauri-apps/api/event";
import { getCurrentWindow } from "@tauri-apps/api/window";

document.getElementById("resume-btn")?.addEventListener("click", async () => {
  // Emit the toggle command to start working again
  await emit("ipc-toggle");
  await getCurrentWindow().hide();
});

// Allow escaping out of the alert without resuming
document.addEventListener("keydown", async (e) => {
  if (e.key === "Escape") {
    await getCurrentWindow().hide();
  }
});
