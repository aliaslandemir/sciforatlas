import type { CitationGraph } from "../types";
// Scores describe only the bounded, currently displayed neighborhood.
export function pageRank(
  graph: CitationGraph,
  iterations = 50,
): Map<string, number> {
  const ids = graph.publications.map((p) => p.id);
  const n = ids.length;
  if (!n) return new Map();
  const outgoing = new Map(ids.map((id) => [id, new Set<string>()]));
  for (const edge of graph.edges)
    if (outgoing.has(edge.target)) outgoing.get(edge.source)?.add(edge.target);
  let scores = new Map(ids.map((id) => [id, 1 / n]));
  for (let i = 0; i < iterations; i++) {
    const dangling = ids
      .filter((id) => !outgoing.get(id)!.size)
      .reduce((s, id) => s + scores.get(id)!, 0);
    const next = new Map(
      ids.map((id) => [id, (1 - 0.85) / n + (0.85 * dangling) / n]),
    );
    for (const id of ids) {
      const targets = outgoing.get(id)!;
      for (const target of targets)
        next.set(
          target,
          next.get(target)! + (0.85 * scores.get(id)!) / targets.size,
        );
    }
    scores = next;
  }
  return scores;
}
