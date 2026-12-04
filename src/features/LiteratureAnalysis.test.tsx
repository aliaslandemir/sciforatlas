import { beforeEach, expect, it, vi } from "vitest";
import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import LiteratureAnalysis from "./LiteratureAnalysis";
import { literature, csv, type Collection } from "../services/literature";
vi.mock("../services/api", () => ({ desktopAvailable: () => true }));
vi.mock("../services/literature", async (importOriginal) => {
  const original =
    await importOriginal<typeof import("../services/literature")>();
  return {
    ...original,
    literature: {
      folder: vi.fn(),
      run: vi.fn(),
      progress: vi.fn(),
      cancel: vi.fn(),
      result: vi.fn(),
      article: vi.fn(),
    },
  };
});
const collection: Collection = {
  incomplete: false,
  errors: [],
  options: {
    recursive: false,
    convert: false,
    include_references: false,
    stopwords: [],
    sections: [],
  },
  articles: [],
  duplicates: [],
  years: {},
  terms: [],
  phrases: [],
  keywords: [],
  authors: [],
  cited_dois: [],
  methods: [],
  materials: [],
  cooccurrence_labels: [],
  cooccurrence: [],
  similarity_labels: [],
  similarity: [],
  overlap: [],
  word_count_box: [],
};
const progress = {
  running: false,
  total: 0,
  completed: 0,
  converted: 0,
  cached: 0,
  errors: [],
  cancelled: false,
  elapsed_ms: 0,
  conversion_ms: 0,
  article_ms: 0,
  collection_ms: 0,
};
beforeEach(() => {
  vi.clearAllMocks();
  vi.mocked(literature.result).mockResolvedValue(null);
  vi.mocked(literature.progress).mockResolvedValue(progress);
});
it("selects a native folder and analyzes Markdown without requiring output", async () => {
  vi.mocked(literature.folder).mockResolvedValue("/selected/input");
  vi.mocked(literature.run).mockResolvedValue(collection);
  render(<LiteratureAnalysis />);
  expect(
    screen.getByRole("button", { name: "Scan and analyze" }),
  ).toBeDisabled();
  fireEvent.click(screen.getByRole("button", { name: "Select input folder" }));
  await screen.findByText("/selected/input");
  fireEvent.change(screen.getByLabelText("Custom stopwords"), {
    target: { value: "soil, forest" },
  });
  fireEvent.click(screen.getByRole("button", { name: "Scan and analyze" }));
  await waitFor(() =>
    expect(literature.run).toHaveBeenCalledWith(
      expect.objectContaining({
        convert: false,
        stopwords: ["soil", "forest"],
      }),
    ),
  );
  fireEvent.click(screen.getByRole("tab", { name: "Collection Analysis" }));
  expect(
    await screen.findByRole("button", { name: "Export collection JSON" }),
  ).toBeInTheDocument();
});
it("requires output for conversion and displays backend errors", async () => {
  vi.mocked(literature.folder)
    .mockResolvedValueOnce("/input")
    .mockResolvedValueOnce("/output");
  vi.mocked(literature.run).mockRejectedValue(
    new Error("Cannot read selected folder"),
  );
  render(<LiteratureAnalysis />);
  fireEvent.click(screen.getByRole("button", { name: "Select input folder" }));
  await screen.findByText("/input");
  fireEvent.click(
    screen.getByLabelText("Convert PDFs to Markdown before analysis"),
  );
  expect(
    screen.getByRole("button", { name: "Scan and analyze" }),
  ).toBeDisabled();
  fireEvent.click(screen.getByRole("button", { name: "Select output folder" }));
  await screen.findByText("/output");
  fireEvent.click(screen.getByRole("button", { name: "Scan and analyze" }));
  expect(await screen.findByRole("alert")).toHaveTextContent(
    "Cannot read selected folder",
  );
});
it("escapes spreadsheet formulas and complex CSV values", () => {
  expect(csv([["=1+1", 'a"b', null, { source: "x" }]])).toBe(
    '"\'=1+1","a""b","","{""source"":""x""}"',
  );
});

it("keeps partial PDF extraction notices visible in saved collections", async () => {
  vi.mocked(literature.result).mockResolvedValue({
    ...collection,
    incomplete: true,
    warnings: ["Partial PDF extraction: page 12 requires OCR."],
  });
  render(<LiteratureAnalysis />);
  expect(
    await screen.findByText(/Partial PDF extraction: page 12/),
  ).toBeInTheDocument();
  expect(
    screen.getByText(/Partial analysis: cancelled, unreadable pages/),
  ).toBeInTheDocument();
});
