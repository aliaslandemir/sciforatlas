import { describe, it, expect, vi, beforeEach } from "vitest";
import { render, screen, fireEvent, waitFor } from "@testing-library/react";
import App from "./App";
import { api, safeUrl } from "./services/api";
import { download } from "./services/export";
vi.mock("./services/export", async (original) => ({
  ...(await original<typeof import("./services/export")>()),
  download: vi.fn().mockResolvedValue(true),
}));
import type { Publication, SearchResult } from "./types";
vi.mock("./services/api", async (importOriginal) => ({
  ...(await importOriginal<typeof import("./services/api")>()),
  desktopAvailable: () => true,
  api: {
    search: vi.fn(),
    cancel: vi.fn(),
    save: vi.fn(),
    library: vi.fn(),
    remove: vi.fn(),
    saveMonitor: vi.fn(),
    monitors: vi.fn(),
    datasets: vi.fn(),
  },
}));
const paper: Publication = {
  id: "test",
  provider_id: "https://openalex.org/W123",
  title: "Test fixture publication",
  authors: ["Fixture Author"],
  doi: null,
  year: 2020,
  journal: null,
  citations: null,
  abstract_text: "Fixture abstract",
  is_oa: true,
  landing_url: null,
  pdf_url: null,
  publication_type: null,
  metric_source: "OpenAlex",
  retrieved_at: "2026-11-25T00:00:00Z",
};
const result: SearchResult = {
  publications: [paper],
  total: 1,
  page: 1,
  per_page: 25,
  cached: false,
};
beforeEach(() => {
  vi.clearAllMocks();
  vi.mocked(api.search).mockResolvedValue(result);
  vi.mocked(api.save).mockResolvedValue("saved");
  vi.mocked(api.library).mockResolvedValue(result);
});
function search() {
  fireEvent.change(screen.getByLabelText("Search publications"), {
    target: { value: "test topic" },
  });
  fireEvent.click(screen.getByRole("button", { name: "Search" }));
}
describe("discovery and library", () => {
  it("searches, inspects provenance and saves a publication", async () => {
    render(<App />);
    search();
    fireEvent.click(await screen.findByRole("button", { name: paper.title }));
    expect(screen.getByText(/Metadata and citation count/)).toHaveTextContent(
      "OpenAlex",
    );
    expect(screen.getByText("Fixture abstract")).toBeInTheDocument();
    fireEvent.click(screen.getByRole("button", { name: "Save to library" }));
    await screen.findByText("Saved to your local library.");
    expect(api.save).toHaveBeenCalledWith(paper);
  });
  it("reports actionable provider failures", async () => {
    vi.mocked(api.search).mockRejectedValue(
      new Error("Rate limit reached. Wait before retrying."),
    );
    render(<App />);
    search();
    expect(await screen.findByRole("alert")).toHaveTextContent(
      "Wait before retrying",
    );
  });
  it("ignores a late response after cancellation", async () => {
    let resolve!: (r: SearchResult) => void;
    vi.mocked(api.search).mockReturnValue(
      new Promise((r) => {
        resolve = r;
      }),
    );
    render(<App />);
    search();
    fireEvent.click(screen.getByRole("button", { name: "Cancel" }));
    resolve(result);
    await waitFor(() => expect(api.cancel).toHaveBeenCalledOnce());
    expect(
      screen.queryByRole("button", { name: paper.title }),
    ).not.toBeInTheDocument();
  });
  it("opens the offline library and removes a saved item", async () => {
    vi.mocked(api.remove).mockResolvedValue();
    render(<App />);
    fireEvent.click(screen.getByRole("button", { name: /Library/ }));
    await screen.findByRole("button", { name: paper.title });
    expect(api.library).toHaveBeenCalledWith("", 1);
    fireEvent.click(
      screen.getByRole("button", { name: `Remove ${paper.title}` }),
    );
    await waitFor(() => expect(api.remove).toHaveBeenCalledWith("test"));
  });
  it("rejects untrusted link schemes", () => {
    expect(safeUrl("javascript:alert(1)")).toBeUndefined();
    expect(safeUrl("file:///etc/passwd")).toBeUndefined();
    expect(safeUrl("https://doi.org/10.1234/test")).toBe(
      "https://doi.org/10.1234/test",
    );
  });
});

it("exports selected papers across library pages and clears selection", async () => {
  const second = { ...paper, id: "second", title: "Second paper" };
  vi.mocked(api.library).mockImplementation(async (_text, page) => ({
    ...result,
    page,
    total: 26,
    publications: page === 1 ? [paper] : [second],
  }));
  render(<App />);
  fireEvent.click(screen.getByRole("button", { name: /Library/ }));
  fireEvent.click(await screen.findByLabelText(`Select ${paper.title}`));
  fireEvent.click(screen.getByRole("button", { name: /Next/ }));
  fireEvent.click(await screen.findByLabelText("Select Second paper"));
  expect(screen.getByText("2 selected across pages")).toBeInTheDocument();
  fireEvent.click(screen.getByRole("button", { name: "Download selected" }));
  await waitFor(() =>
    expect(download).toHaveBeenCalledWith(
      "sciforatlas-library.bib",
      expect.stringContaining("Second paper"),
    ),
  );
  expect(vi.mocked(download).mock.calls.at(-1)![1]).toContain(paper.title);
  fireEvent.click(screen.getByRole("button", { name: "Clear selection" }));
  expect(
    screen.getByRole("button", { name: "Download selected" }),
  ).toBeDisabled();
});
it("uses precise keyword groups and multiple providers", async () => {
  render(<App />);
  fireEvent.change(screen.getByLabelText("All of these concepts"), {
    target: { value: "climate, forest" },
  });
  fireEvent.change(screen.getByLabelText("Any of these concepts"), {
    target: { value: "soil, water" },
  });
  fireEvent.click(screen.getByRole("button", { name: "Use query" }));
  fireEvent.click(screen.getByLabelText("Europe PMC"));
  fireEvent.click(screen.getByRole("button", { name: "Search" }));
  await waitFor(() =>
    expect(api.search).toHaveBeenCalledWith(
      expect.objectContaining({
        text: '"climate" AND "forest" AND ("soil" OR "water")',
        providers: ["OpenAlex", "Europe PMC"],
      }),
      expect.any(String),
    ),
  );
});
it("finds local evidence without an AI call", async () => {
  render(<App />);
  fireEvent.click(screen.getByRole("button", { name: "Evidence Search" }));
  fireEvent.change(screen.getByLabelText("Keywords or question"), {
    target: { value: "What is fixture?" },
  });
  fireEvent.click(screen.getByRole("button", { name: "Find evidence" }));
  expect(await screen.findByText("Fixture abstract")).toBeInTheDocument();
  expect(api.search).not.toHaveBeenCalled();
});
it("saves the submitted query for monitoring", async () => {
  vi.mocked(api.saveMonitor).mockResolvedValue();
  render(<App />);
  search();
  fireEvent.click(
    await screen.findByRole("button", { name: "Monitor this search" }),
  );
  await waitFor(() =>
    expect(api.saveMonitor).toHaveBeenCalledWith(
      expect.objectContaining({
        query: expect.objectContaining({ text: "test topic", sort: "date" }),
        seen: [],
      }),
    ),
  );
});
it("paginates the merged snapshot and labels incomplete counts", async () => {
  vi.mocked(api.search).mockResolvedValue({
    ...result,
    total: 26,
    snapshot_id: "snapshot-test",
    count_kind: "incomplete",
    provider_total: 2000,
  });
  render(<App />);
  search();
  expect(
    await screen.findByText(/26 unique retrieved results/),
  ).toBeInTheDocument();
  expect(screen.getByText("Page 1 of 2")).toBeInTheDocument();
  fireEvent.click(screen.getByRole("button", { name: /Next/ }));
  await waitFor(() =>
    expect(api.search).toHaveBeenLastCalledWith(
      expect.objectContaining({ page: 2, snapshot_id: "snapshot-test" }),
      expect.any(String),
    ),
  );
});
