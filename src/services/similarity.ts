import type { Publication } from "../types";

// Deliberately lexical: no stemming, synonyms, embeddings or remote processing.
const stopWords = new Set(
  "a an and are as at be been being by for from had has have in into is it its of on or that the their these this those to was were will with".split(
    " ",
  ),
);
function words(text: string | null): Set<string> {
  return new Set(
    (
      text
        ?.normalize("NFKC")
        .toLowerCase()
        .match(/[\p{L}\p{N}]+/gu) ?? []
    ).filter((word) => !stopWords.has(word)),
  );
}
export function wordOverlap(
  reference: string | null,
  candidate: string | null,
) {
  const a = words(reference);
  const b = words(candidate);
  if (!a.size || !b.size) return null;
  const shared = [...a].filter((word) => b.has(word)).sort();
  const union = new Set([...a, ...b]).size;
  return { shared, union, percent: (100 * shared.length) / union };
}
export function chronologicalPapers(papers: Publication[]): Publication[] {
  return [...papers].sort((a, b) => {
    const yearA = a.publication_date?.slice(0, 4) ?? a.year;
    const yearB = b.publication_date?.slice(0, 4) ?? b.year;
    return (
      Number(yearA ?? Infinity) - Number(yearB ?? Infinity) ||
      (a.publication_date ?? `${a.year ?? "9999"}`).localeCompare(
        b.publication_date ?? `${b.year ?? "9999"}`,
      ) ||
      a.title.localeCompare(b.title) ||
      a.id.localeCompare(b.id)
    );
  });
}
