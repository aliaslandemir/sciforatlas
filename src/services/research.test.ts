import { describe, it, expect } from "vitest";
import { exportPublications, graphML } from "./export";
import { pageRank } from "./graph";
import { buildQuery } from "../features/KeywordBuilder";
import type { Publication } from "../types";
const paper: Publication = {
  id: "A",
  provider_id: "https://openalex.org/W1",
  doi: null,
  title: "A {test} & 10%",
  authors: ["Doe, Jane", "Test Author"],
  year: null,
  journal: null,
  citations: null,
  abstract_text: null,
  is_oa: null,
  landing_url: null,
  pdf_url: null,
  publication_type: null,
  metric_source: "OpenAlex",
  retrieved_at: "2026-11-25T00:00:00Z",
};
describe("research utilities", () => {
  it("builds grouped positive and excluded exact concepts", () => {
    expect(buildQuery("climate change, forest", "water, soil", "marine")).toBe(
      '"climate change" AND "forest" AND ("water" OR "soil") NOT "marine"',
    );
    expect(buildQuery("", "", "marine")).toBe("");
  });
  it("escapes BibTeX and omits unknown fields with unique keys", () => {
    const text = exportPublications([paper, paper], "bib");
    expect(text).toContain("A \\{test\\} \\& 10\\%");
    expect(text).not.toContain("year =");
    expect(text).toContain("sciforatlas1");
    expect(text).toContain("sciforatlas2");
    expect(text).toContain("Doe, Jane and Test Author");
  });
  it("escapes CSV cells and spreadsheet formulas and preserves null in JSON", () => {
    expect(
      exportPublications([{ ...paper, title: "=SUM(1,2)" }], "csv"),
    ).toContain('"\'=SUM(1,2)"');
    expect(
      JSON.parse(exportPublications([paper], "json"))[0].citations,
    ).toBeNull();
    expect(
      exportPublications([{ ...paper, title: 'quoted "title"' }], "csv"),
    ).toContain('quoted ""title""');
  });
  it("prevents RIS line injection", () => {
    expect(
      exportPublications([{ ...paper, title: "Title\nER  -" }], "ris"),
    ).toContain("TI  - Title ER  -\n");
  });
  it("exports directed graph XML and computes normalized bounded PageRank", () => {
    const graph = {
      publications: [paper, { ...paper, id: "B", title: "Other" }],
      edges: [{ source: "A", target: "B" }],
      truncated: false,
    };
    const scores = pageRank(graph);
    expect(scores.get("B")!).toBeGreaterThan(scores.get("A")!);
    expect([...scores.values()].reduce((a, b) => a + b, 0)).toBeCloseTo(1);
    expect(graphML(graph)).toContain("&amp;");
    expect(graphML(graph)).toContain('edgedefault="directed"');
  });
});
