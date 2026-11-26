import { useEffect, useState } from "react";
import { isTauri } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";

export default function DisplayControls() {
  const [size, setSize] = useState(
    () => localStorage.getItem("sciforatlas-text-size") ?? "comfortable",
  );
  const [error, setError] = useState("");
  useEffect(() => {
    document.documentElement.dataset.textSize = size;
    localStorage.setItem("sciforatlas-text-size", size);
  }, [size]);
  async function fullscreen() {
    setError("");
    try {
      if (isTauri()) {
        const window = getCurrentWindow();
        await window.setFullscreen(!(await window.isFullscreen()));
      } else if (document.fullscreenElement) {
        await document.exitFullscreen();
      } else {
        await document.documentElement.requestFullscreen();
      }
    } catch {
      setError(
        "Full screen is unavailable. You can maximize the window using its title bar.",
      );
    }
  }
  return (
    <div className="display-controls">
      <label>
        Text size
        <select
          aria-label="Text size"
          value={size}
          onChange={(e) => setSize(e.target.value)}
        >
          <option value="comfortable">Comfortable</option>
          <option value="large">Large</option>
          <option value="largest">Extra large</option>
        </select>
      </label>
      <button
        type="button"
        onClick={() => void fullscreen()}
        title="Toggle full screen. Press Escape to leave browser full screen."
      >
        Toggle full screen
      </button>
      {error && <span role="alert">{error}</span>}
    </div>
  );
}
