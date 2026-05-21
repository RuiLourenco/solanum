import { emit } from "@tauri-apps/api/event";
import { getCurrentWindow } from "@tauri-apps/api/window";

document.getElementById("resume-btn")?.addEventListener("click", async () => {
  await emit("ipc-toggle");
  await getCurrentWindow().hide();
});

document.getElementById("stop-btn")?.addEventListener("click", async () => {
  await emit("ipc-stop");
  await getCurrentWindow().hide();
});

document.addEventListener("keydown", async (e) => {
  if (e.key === "Escape") await getCurrentWindow().hide();
});
