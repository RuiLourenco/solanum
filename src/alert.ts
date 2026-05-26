import { emit } from "@tauri-apps/api/event";
import { getCurrentWindow } from "@tauri-apps/api/window";

document.getElementById("resume-btn")?.addEventListener("click", async () => {
  // Emit the toggle command to start working again
  await emit("ipc-toggle");
  await getCurrentWindow().hide();
});

// Allow escaping out of the alert without resuming
document.addEventListener("keydown", async (e) => {
  const isInput = document.activeElement?.tagName === "INPUT";

  // Always close on Escape. Only close on 'q' if we aren't typing in a box!
  if (e.key === "Escape" || (e.key.toLowerCase() === "q" && !isInput)) {
    await getCurrentWindow().hide();
  }
});
