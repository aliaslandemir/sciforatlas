import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import { afterEach, expect, it, vi } from "vitest";
import DisplayControls from "./DisplayControls";
vi.mock("@tauri-apps/api/core", () => ({ isTauri: () => false }));
afterEach(() => {
  localStorage.removeItem("sciforatlas-text-size");
  delete document.documentElement.dataset.textSize;
  vi.restoreAllMocks();
});
it("persists reading size and applies it to the entire interface", () => {
  render(<DisplayControls />);
  fireEvent.change(screen.getByLabelText("Text size"), {
    target: { value: "largest" },
  });
  expect(document.documentElement.dataset.textSize).toBe("largest");
  expect(localStorage.getItem("sciforatlas-text-size")).toBe("largest");
});
it("reports unavailable full screen with a window-management fallback", async () => {
  render(<DisplayControls />);
  fireEvent.click(screen.getByRole("button", { name: "Toggle full screen" }));
  await waitFor(() =>
    expect(screen.getByRole("alert")).toHaveTextContent("maximize the window"),
  );
});
