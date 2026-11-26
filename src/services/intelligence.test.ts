import { expect, it } from "vitest";
import { analyzeGraph, cosine, tfidf, communities } from "./intelligence";
import type { Publication, CitationGraph } from "../types";
function paper(
  id: string,
  title: string,
  year: number | null = 2020,
): Publication {
  return {
    id,
    provider_id: id,
    title,
    year,
    doi: null,
    authors: [],
    journal: null,
    citations: null,
    abstract_text: null,
    is_oa: null,
    landing_url: null,
    pdf_url: null,
    publication_type: null,
    metric_source: "fixture",
    retrieved_at: "fixture",
  };
}
it("uses corpus-weighted cosine and preserves unavailable evidence", () => {
  const vectors = tfidf([
    paper("a", "forest forest water"),
    paper("b", "forest water"),
    paper("c", "quantum photon"),
    paper("d", "Untitled publication"),
  ]);
  expect(cosine(vectors[0], vectors[0])).toBeCloseTo(1);
  expect(cosine(vectors[0], vectors[1])!).toBeGreaterThan(0.9);
  expect(cosine(vectors[0], vectors[2])).toBe(0);
  expect(cosine(vectors[0], vectors[3])).toBeNull();
});
it("separates dense citation groups and isolated papers deterministically", () => {
  const graph: CitationGraph = {
    publications: "abcdefg".split("").map((id) => paper(id, id)),
    edges: [
      { source: "a", target: "b" },
      { source: "b", target: "c" },
      { source: "c", target: "a" },
      { source: "d", target: "e" },
      { source: "e", target: "f" },
      { source: "f", target: "d" },
      { source: "c", target: "d" },
    ],
    truncated: false,
  };
  const groups = communities(graph);
  expect(groups.get("a")).toBe(groups.get("b"));
  expect(groups.get("a")).not.toBe(groups.get("e"));
  expect(groups.get("g")).not.toBe(groups.get("a"));
  expect(
    communities({ ...graph, publications: [...graph.publications].reverse() }),
  ).toEqual(groups);
});
it("ranks dated foundational candidates and separates text topics without inventing metrics", () => {
  const graph: CitationGraph = {
    seed_id: "a",
    publications: [
      paper("a", "forest water ecology", 2020),
      paper("b", "forest water soil", 1990),
      paper("c", "forest water carbon", 2022),
      paper("d", "quantum photon electron", 2010),
      paper("e", "quantum photon physics", 2023),
      paper("f", "quantum photon light", 2021),
    ],
    edges: [
      { source: "a", target: "b" },
      { source: "c", target: "b" },
      { source: "e", target: "d" },
    ],
    truncated: false,
  };
  const result = analyzeGraph(graph);
  expect(result.foundations[0].paper.id).toBe("b");
  expect(result.foundations[0].laterCitations).toBe(2);
  expect(result.topics.get("a")).toBe(result.topics.get("b"));
  expect(result.topics.get("a")).not.toBe(result.topics.get("d"));
  expect(result.similarity.get("a")).toBeCloseTo(1);
  expect(graph.publications[1].research_metrics).toBeUndefined();
});
it("benchmarks the bounded 500-paper/2000-edge analysis", () => {
  const papers = Array.from({ length: 500 }, (_, i) =>
    paper(
      String(i),
      `Topic${i % 8} forest water soil carbon climate ${Array.from({ length: 150 }, (_, j) => `term${(i + j) % 500}`).join(" ")}`,
      1950 + (i % 75),
    ),
  );
  const graph: CitationGraph = {
    publications: papers,
    edges: Array.from({ length: 2000 }, (_, i) => ({
      source: String(i % 500),
      target: String((i + 1 + Math.floor(i / 500)) % 500),
    })),
    truncated: true,
  };
  const result = analyzeGraph(graph);
  expect(result.scores.size).toBe(500);
  expect(result.topicGroups.length).toBeLessThanOrEqual(8);
  expect(Number.isFinite(result.elapsedMs)).toBe(true);
});
it("includes the assessed paper when later papers establish its local influence", () => {
  const graph: CitationGraph = {
    seed_id: "seed",
    publications: [
      paper("seed", "Forest ecology", 2000),
      paper("later", "Forest ecology evidence", 2010),
    ],
    edges: [{ source: "later", target: "seed" }],
    truncated: false,
  };
  const analysis = analyzeGraph(graph);
  expect(analysis.foundations[0].paper.id).toBe("seed");
  expect(analysis.distances.get("later")).toBe(1);
});
