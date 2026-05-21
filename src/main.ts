import { invoke } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window"; // Add this

const form = document.getElementById("timer-form") as HTMLFormElement;
const nameInput = document.getElementById("task-name") as HTMLInputElement;
const tagInput = document.getElementById("task-tag") as HTMLInputElement;

form.addEventListener("submit", async (e) => {
  e.preventDefault();
  
  const name = nameInput.value.trim();
  const tag = tagInput.value.trim();
  
  if (name && tag) {
    try {
      // Send the data to the Rust daemon
      await invoke("submit_new_timer", { name, tag });
      
      // Clear the inputs for the next time you trigger the shortcut
      nameInput.value = "";
      tagInput.value = "";
    } catch (error) {
      console.error("Failed to start timer:", error);
    }
  }
});

// Allow hitting Escape to hide the window without starting a timer
// Reliable Escape Hatch
document.addEventListener("keydown", async (e) => {
  if (e.key === "Escape") {
    await getCurrentWindow().hide();
  }
});
