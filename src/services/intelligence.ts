import type { CitationGraph, Publication } from "../types";
import { pageRank } from "./graph";
const stop = new Set(
  "a an and are as at be been being by for from had has have in into is it its of on or that the their these this those to was were will with we our study results using based analysis".split(
    " ",
  ),
);
type Vector = Map<string, number>;
function terms(p: Publication): string[] {
  const title = p.title === "Untitled publication" ? "" : p.title;
  return (
    `${title} ${title} ${p.abstract_text ?? ""}`
      .slice(0, 16000)
      .normalize("NFKC")
      .toLowerCase()
      .match(/[\p{L}\p{N}]{2,}/gu)
      ?.filter((t) => !stop.has(t))
      .slice(0, 1500) ?? []
  );
}
function normalize(v: Vector): Vector {
  const norm = Math.sqrt([...v.values()].reduce((sum, x) => sum + x * x, 0));
  return new Map([...v].map(([term, x]) => [term, norm ? x / norm : 0]));
}
export function cosine(a: Vector, b: Vector): number | null {
  if (!a.size || !b.size) return null;
  let dot = 0;
  for (const [term, value] of a) dot += value * (b.get(term) ?? 0);
  return Math.min(1, Math.max(0, dot));
}
export function tfidf(papers: Publication[]): Vector[] {
  const documents = papers.map(terms);
  const df = new Map<string, number>();
  for (const tokens of documents)
    for (const term of new Set(tokens)) df.set(term, (df.get(term) ?? 0) + 1);
  const vocabulary = new Set(
    [...df]
      .sort((a, b) => b[1] - a[1] || a[0].localeCompare(b[0]))
      .slice(0, 4000)
      .map(([term]) => term),
  );
  return documents.map((tokens) => {
    const counts = new Map<string, number>();
    for (const term of tokens)
      if (vocabulary.has(term)) counts.set(term, (counts.get(term) ?? 0) + 1);
    return normalize(
      new Map(
        [...counts].map(([term, count]) => [
          term,
          (1 + Math.log(count)) *
            (1 + Math.log((1 + papers.length) / (1 + df.get(term)!))),
        ]),
      ),
    );
  });
}
export interface Group {
  id: number;
  label: string;
  members: string[];
}
function keywords(vectors: Vector[]): string {
  const weights = new Map<string, number>();
  for (const v of vectors)
    for (const [term, x] of v) weights.set(term, (weights.get(term) ?? 0) + x);
  return (
    [...weights]
      .sort((a, b) => b[1] - a[1] || a[0].localeCompare(b[0]))
      .slice(0, 4)
      .map(([t]) => t)
      .join(" · ") || "No comparable text"
  );
}
// Deterministic greedy node moves that increase modularity on the undirected projection.
export function communities(graph: CitationGraph): Map<string, number> {
  const ids = graph.publications.map((p) => p.id).sort();
  const neighbors = new Map(ids.map((id) => [id, new Set<string>()]));
  for (const e of graph.edges)
    if (
      e.source !== e.target &&
      neighbors.has(e.source) &&
      neighbors.has(e.target)
    ) {
      neighbors.get(e.source)!.add(e.target);
      neighbors.get(e.target)!.add(e.source);
    }
  const labels = new Map(ids.map((id) => [id, id]));
  const volumes = new Map(ids.map((id) => [id, neighbors.get(id)!.size]));
  const total = [...volumes.values()].reduce((a, b) => a + b, 0);
  if (total)
    for (let pass = 0; pass < 20; pass++) {
      let changed = false;
      for (const id of ids) {
        const degree = neighbors.get(id)!.size;
        if (!degree) continue;
        const old = labels.get(id)!;
        volumes.set(old, volumes.get(old)! - degree);
        const weights = new Map<string, number>();
        for (const other of neighbors.get(id)!) {
          const label = labels.get(other)!;
          weights.set(label, (weights.get(label) ?? 0) + 1);
        }
        const gain = (label: string) =>
          (weights.get(label) ?? 0) -
          (degree * (volumes.get(label) ?? 0)) / total;
        let best = old;
        let bestGain = gain(old);
        for (const label of [...weights.keys()].sort()) {
          const score = gain(label);
          if (score > bestGain + 1e-12) {
            best = label;
            bestGain = score;
          }
        }
        labels.set(id, best);
        volumes.set(best, (volumes.get(best) ?? 0) + degree);
        if (best !== old) changed = true;
      }
      if (!changed) break;
    }
  const unique = [...new Set(labels.values())].sort();
  return new Map(ids.map((id) => [id, unique.indexOf(labels.get(id)!) + 1]));
}
// Bounded spherical k-means over sparse unit TF-IDF vectors. No model or GPU.
function topicLabels(vectors: Vector[]): number[] {
  const valid = vectors.map((v, i) => (v.size ? i : -1)).filter((i) => i >= 0);
  if (!valid.length) return vectors.map(() => 0);
  const k = Math.min(8, Math.max(1, Math.round(Math.sqrt(valid.length / 2))));
  const centers = [vectors[valid[0]]];
  while (centers.length < k) {
    const candidates = valid
      .map((i) => ({
        i,
        score: Math.max(...centers.map((c) => cosine(vectors[i], c) ?? 0)),
      }))
      .sort((a, b) => a.score - b.score || a.i - b.i);
    if (candidates[0].score > 0.999999) break;
    centers.push(vectors[candidates[0].i]);
  }
  let labels = vectors.map(() => 0);
  for (let pass = 0; pass < 8; pass++) {
    const next = vectors.map((v) => {
      if (!v.size) return 0;
      let best = 0;
      let score = -1;
      centers.forEach((c, i) => {
        const similarity = cosine(v, c) ?? 0;
        if (similarity > score) {
          score = similarity;
          best = i;
        }
      });
      return best + 1;
    });
    if (pass && next.every((v, i) => v === labels[i])) break;
    labels = next;
    centers.forEach((_, i) => {
      const sum = new Map<string, number>();
      vectors.forEach((v, j) => {
        if (labels[j] === i + 1)
          for (const [t, x] of v) sum.set(t, (sum.get(t) ?? 0) + x);
      });
      if (sum.size) centers[i] = normalize(sum);
    });
  }
  return labels;
}
export interface Intelligence {
  distances: Map<string, number>;
  scores: Map<string, number>;
  similarity: Map<string, number | null>;
  communities: Map<string, number>;
  topics: Map<string, number>;
  communityGroups: Group[];
  topicGroups: Group[];
  foundations: { paper: Publication; score: number; laterCitations: number }[];
  elapsedMs: number;
}
export function analyzeGraph(graph: CitationGraph): Intelligence {
  const start = performance.now();
  const papers = [...graph.publications].sort((a, b) =>
    a.id.localeCompare(b.id),
  );
  const vectors = tfidf(papers);
  const anchor = graph.seed_id ?? graph.publications[0]?.id;
  const seedIndex = papers.findIndex((p) => p.id === anchor);
  const seed = vectors[seedIndex] ?? new Map();
  const adjacency = new Map(papers.map((p) => [p.id, new Set<string>()]));
  for (const e of graph.edges) {
    adjacency.get(e.source)?.add(e.target);
    adjacency.get(e.target)?.add(e.source);
  }
  const distances = new Map<string, number>();
  if (anchor) {
    distances.set(anchor, 0);
    const queue = [anchor];
    for (let i = 0; i < queue.length; i++) {
      for (const neighbor of adjacency.get(queue[i]) ?? []) {
        if (!distances.has(neighbor)) {
          distances.set(neighbor, distances.get(queue[i])! + 1);
          queue.push(neighbor);
        }
      }
    }
  }
  const scores = pageRank(graph);
  const network = communities(graph);
  const topic = topicLabels(vectors);
  const topics = new Map(papers.map((p, i) => [p.id, topic[i]]));
  const group = (labels: Map<string, number>): Group[] =>
    [...new Set(labels.values())]
      .sort((a, b) => a - b)
      .map((id) => {
        const indices = papers
          .map((p, i) => (labels.get(p.id) === id ? i : -1))
          .filter((i) => i >= 0);
        return {
          id,
          label: keywords(indices.map((i) => vectors[i])),
          members: indices.map((i) => papers[i].id),
        };
      });
  const byId = new Map(papers.map((p) => [p.id, p]));
  const incoming = new Map<string, Set<string>>();
  for (const e of graph.edges) {
    const from = byId.get(e.source),
      to = byId.get(e.target);
    if (from?.year != null && to?.year != null && from.year > to.year) {
      if (!incoming.has(to.id)) incoming.set(to.id, new Set());
      incoming.get(to.id)!.add(from.id);
    }
  }
  const assessed = byId.get(anchor);
  const foundations = papers
    .filter(
      (p) =>
        p.year != null &&
        assessed?.year != null &&
        p.year <= assessed.year &&
        incoming.has(p.id),
    )
    .map((p) => ({
      paper: p,
      laterCitations: incoming.get(p.id)!.size,
      score: (scores.get(p.id) ?? 0) * (1 + incoming.get(p.id)!.size),
    }))
    .sort((a, b) => b.score - a.score || a.paper.id.localeCompare(b.paper.id))
    .slice(0, 5);
  return {
    distances,
    scores,
    similarity: new Map(papers.map((p, i) => [p.id, cosine(vectors[i], seed)])),
    communities: network,
    topics,
    communityGroups: group(network),
    topicGroups: group(topics),
    foundations,
    elapsedMs: performance.now() - start,
  };
}
