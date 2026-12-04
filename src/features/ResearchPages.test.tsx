import { beforeEach, expect, it, vi } from "vitest";
import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import CitationMap from "./CitationMap";
import Timeline from "./Timeline";
import { api } from "../services/api";
import { type Publication } from "../types";
vi.mock("../services/api", () => ({
  safeUrl: (s: string | null) => (s?.startsWith("https://") ? s : undefined),
  api: {
    search: vi.fn(),
    save: vi.fn(),
    graph: vi.fn(),
    cancel: vi.fn().mockResolvedValue(undefined),
    library: vi.fn(),
    timeline: vi.fn(),
  },
}));
vi.mock("cytoscape", () => ({
  default: () => ({ on: vi.fn(), destroy: vi.fn() }),
}));
vi.mock("plotly.js-basic-dist-min", () => ({
  default: { newPlot: vi.fn().mockResolvedValue(undefined), purge: vi.fn() },
}));
const paper: Publication = {
  id: "https://openalex.org/W123",
  provider_id: "https://openalex.org/W123",
  title: "Fixture paper",
  authors: [],
  doi: null,
  year: 2020,
  journal: null,
  citations: null,
  abstract_text: "Fixture abstract",
  is_oa: null,
  landing_url: null,
  pdf_url: null,
  publication_type: null,
  metric_source: "OpenAlex",
  retrieved_at: "2026-11-25T00:00:00Z",
};
beforeEach(() => vi.clearAllMocks());
it("explores a citation seed with explicit bounds and provenance", async () => {
  vi.mocked(api.graph).mockResolvedValue({
    publications: [paper],
    edges: [],
    truncated: true,
  });
  render(<CitationMap seed={paper} />);
  fireEvent.click(screen.getByRole("button", { name: "Explore" }));
  expect(await screen.findByText(/Limit reached/)).toBeInTheDocument();
  expect(api.graph).toHaveBeenCalledWith(
    paper.provider_id,
    expect.objectContaining({ direction: "references", depth: 2 }),
    null,
    expect.any(String),
  );
  expect(screen.getByText(/Neighborhood PageRank/)).toBeInTheDocument();
  expect(screen.getByText("Fixture abstract")).toBeInTheDocument();
});
it("shows timeline years and keeps unknown citations distinct from zero", async () => {
  vi.mocked(api.timeline).mockResolvedValue({
    years: [{ year: 2020, count: 1 }],
    publications: [paper],
    total: 1,
    page: 1,
  });
  render(<Timeline />);
  await screen.findByText("Fixture paper");
  expect(screen.getByText("Unknown")).toBeInTheDocument();
  expect(screen.getByLabelText("Filter library by year")).toBeInTheDocument();
});
it("orders citation cards by date and compares against the assessed paper after selection", async () => {
  const anchor = {
    ...paper,
    title: "Forest water",
    abstract_text: "Soil water",
    publication_date: "2020-06-01",
  };
  const earlier = {
    ...paper,
    id: "earlier",
    provider_id: "https://openalex.org/W2",
    title: "Forest soil",
    abstract_text: null,
    year: 2010,
    journal: "Test journal",
    citations: 0,
  };
  const unknown = { ...paper, id: "unknown", title: "Water", year: null };
  vi.mocked(api.graph).mockResolvedValue({
    session_id: "fixture-session",
    seed_id: anchor.id,
    publications: [anchor, unknown, earlier],
    edges: [{ source: anchor.id, target: earlier.id }],
    truncated: false,
  });
  render(<CitationMap seed={anchor} />);
  fireEvent.click(screen.getByRole("button", { name: "Explore" }));
  await screen.findByRole("article", { name: "Forest soil" });
  expect(
    screen
      .getAllByRole("article")
      .map((card) => card.getAttribute("aria-label")),
  ).toEqual(["Forest soil", "Forest water", "Water"]);
  expect(screen.getByText("2010 (year only)")).toBeInTheDocument();
  expect(
    screen.getByText("2020-06-01", { selector: "time" }),
  ).toBeInTheDocument();
  expect(screen.getByText("Date unknown")).toBeInTheDocument();
  expect(screen.getByText("Test journal")).toBeInTheDocument();
  expect(screen.getByText("0")).toBeInTheDocument();
  expect(screen.getByText("Cited by assessed paper")).toBeInTheDocument();
  expect(screen.getByText("Title overlap: 33%")).toBeInTheDocument();
  expect(screen.getByText("Abstract overlap: Unavailable")).toBeInTheDocument();
  fireEvent.click(screen.getAllByRole("button", { name: "Forest soil" })[0]);
  expect(
    screen.getByRole("heading", { name: "Forest water", level: 2 }),
  ).toBeInTheDocument();
  expect(screen.getByText("Title overlap: 33%")).toBeInTheDocument();
  fireEvent.click(
    screen.getByRole("button", { name: "Expand selected paper" }),
  );
  await waitFor(() =>
    expect(api.graph).toHaveBeenLastCalledWith(
      earlier.provider_id,
      expect.objectContaining({ direction: "references" }),
      "fixture-session",
      expect.any(String),
    ),
  );
});
it("passes graph budgets, preserves the anchor during expansion and cancels requests", async () => {
  vi.mocked(api.graph).mockResolvedValue({
    publications: [paper],
    edges: [],
    truncated: false,
    session_id: "session",
    seed_id: paper.id,
    requests_used: 1,
    cache_hits: 0,
  });
  render(<CitationMap seed={paper} />);
  fireEvent.change(screen.getByLabelText("Exploration depth"), {
    target: { value: "3" },
  });
  fireEvent.change(screen.getByLabelText("API request budget"), {
    target: { value: "4" },
  });
  fireEvent.change(screen.getByLabelText("Citation direction"), {
    target: { value: "both" },
  });
  fireEvent.click(screen.getByRole("button", { name: "Explore" }));
  await screen.findByText(/This operation: 1 API attempts/);
  expect(api.graph).toHaveBeenLastCalledWith(
    paper.provider_id,
    expect.objectContaining({ depth: 3, request_budget: 4, direction: "both" }),
    null,
    expect.any(String),
  );
  fireEvent.click(
    screen.getByRole("button", { name: "Expand selected paper" }),
  );
  await waitFor(() =>
    expect(api.graph).toHaveBeenLastCalledWith(
      paper.provider_id,
      expect.anything(),
      "session",
      expect.any(String),
    ),
  );
  await waitFor(() =>
    expect(screen.getByRole("button", { name: "Explore" })).toBeEnabled(),
  );
  vi.mocked(api.graph).mockReturnValue(new Promise(() => {}));
  fireEvent.click(screen.getByRole("button", { name: "Explore" }));
  fireEvent.click(screen.getByRole("button", { name: "Cancel view" }));
  expect(api.cancel).toHaveBeenCalled();
});
