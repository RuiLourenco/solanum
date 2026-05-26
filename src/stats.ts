import { invoke } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";

interface TagStat { tag: string; total_seconds: number; }

document.addEventListener("keydown", async (e) => {
  const isInput = document.activeElement?.tagName === "INPUT";

  // Always close on Escape. Only close on 'q' if we aren't typing in a box!
  if (e.key === "Escape" || (e.key.toLowerCase() === "q" && !isInput)) {
    await getCurrentWindow().hide();
  }
});

function formatHours(totalSeconds: number): string {
  const hours = (totalSeconds / 3600).toFixed(1);
  return `${hours}h`;
}

async function renderChart() {
  const container = document.getElementById("chart");
  if (!container) return;

  try {
    const stats: TagStat[] = await invoke("get_tag_stats");
    
    if (stats.length === 0) {
      container.innerHTML = "<div style='color:#6c7086'>No data available yet.</div>";
      return;
    }

    // Find the max value to calculate percentage widths for the bars
    const maxSeconds = Math.max(...stats.map(s => s.total_seconds));
    
    container.innerHTML = stats.map(stat => {
      const percentage = Math.max((stat.total_seconds / maxSeconds) * 100, 1); // Min 1% width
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

renderChart();
