import { expect, it, vi } from "vitest";
import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import ProviderCredentials from "./ProviderCredentials";
import { api } from "../services/api";
vi.mock("../services/api", () => ({
  api: {
    credentialStatus: vi
      .fn()
      .mockResolvedValue([{ provider: "OpenAlex", active: false }]),
    configureCredential: vi.fn().mockResolvedValue(undefined),
  },
}));
it("clears credential input after submission and never stores the secret in browser storage", async () => {
  const storage = vi.spyOn(Storage.prototype, "setItem");
  render(<ProviderCredentials />);
  fireEvent.change(screen.getByLabelText("API key"), {
    target: { value: "test-only-secret" },
  });
  fireEvent.click(
    screen.getByRole("button", { name: "Save and activate key" }),
  );
  await waitFor(() =>
    expect(api.configureCredential).toHaveBeenCalledWith(
      "OpenAlex",
      "save",
      "test-only-secret",
    ),
  );
  expect(screen.getByLabelText("API key")).toHaveValue("");
  expect(storage).not.toHaveBeenCalled();
  await screen.findByText(/Key active for this session/);
  storage.mockRestore();
});
