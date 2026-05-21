import { emit } from "@tauri-apps/api/event";
import { getCurrentWindow } from "@tauri-apps/api/window";

document.getElementById("delay-btn")?.addEventListener("click", async () => {
  await emit("ipc-delay-break");
  await getCurrentWindow().hide();
});

document.getElementById("break-btn")?.addEventListener("click", async () => {
  await emit("ipc-start-break");
  await getCurrentWindow().hide();
});

document.addEventListener("keydown", async (e) => {
  if (e.key === "Escape") await getCurrentWindow().hide();
});
