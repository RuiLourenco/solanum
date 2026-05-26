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
  const isInput = document.activeElement?.tagName === "INPUT";

  // Always close on Escape. Only close on 'q' if we aren't typing in a box!
  if (e.key === "Escape" || (e.key.toLowerCase() === "q" && !isInput)) {
    await getCurrentWindow().hide();
  }
});
