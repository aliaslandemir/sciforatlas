import { useEffect, useRef, useState } from "react";
import { api, safeUrl } from "../services/api";
import type { Publication } from "../types";
export default function EvidenceSearch({
  selection,
}: {
  selection: Publication[];
}) {
  const [question, setQuestion] = useState("");
  const [papers, setPapers] = useState<Publication[]>([]);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState("");
  const [searched, setSearched] = useState(false);
  const [scope, setScope] = useState(selection.length ? "selected" : "library");
  const generation = useRef(0);
  useEffect(
    () => () => {
      generation.current++;
    },
    [],
  );
  async function find() {
    const version = ++generation.current;
    setBusy(true);
    setError("");
    setSearched(true);
    try {
      const words =
        question
          .toLowerCase()
          .match(/[\p{L}\p{N}]+/gu)
          ?.filter(
            (w) =>
              w.length > 2 &&
              ![
                "what",
                "which",
                "does",
                "the",
                "and",
                "are",
                "how",
                "with",
                "from",
                "about",
                "for",
                "can",
              ].includes(w),
          ) ?? [];
      if (!words.length)
        throw new Error("Include a specific scientific keyword.");
      const results =
        scope === "selected"
          ? selection.filter((p) =>
              words.every((w) =>
                `${p.title} ${p.abstract_text ?? ""}`.toLowerCase().includes(w),
              ),
            )
          : (await api.library(words.join(" "), 1)).publications;
      if (version === generation.current) setPapers(results);
    } catch (e) {
      if (version === generation.current) {
        setError(String(e));
        setPapers([]);
      }
    } finally {
      if (version === generation.current) setBusy(false);
    }
  }
  return (
    <section className="research-panel">
      <h2>Search saved evidence</h2>
      <p>
        Search titles and abstracts in your library or selected papers. Results
        are source excerpts, not generated answers. Your search stays on this
        device.
      </p>
      <form
        onSubmit={(e) => {
          e.preventDefault();
          void find();
        }}
      >
        <label>
          Keywords or question
          <input
            required
            maxLength={1000}
            value={question}
            onChange={(e) => setQuestion(e.target.value)}
            placeholder="What evidence links forest biodiversity and climate?"
          />
        </label>
        <label>
          Search in
          <select value={scope} onChange={(e) => setScope(e.target.value)}>
            <option value="library">Saved library (first 25 matches)</option>
            <option value="selected" disabled={!selection.length}>
              Selected library papers ({selection.length})
            </option>
          </select>
        </label>
        <button disabled={busy}>{busy ? "Searching…" : "Find evidence"}</button>
      </form>
      {error && <p role="alert">{error}</p>}
      {busy && <p role="status">Searching saved evidence…</p>}
      {searched && !busy && !papers.length && !error && (
        <p>
          No matching evidence. All extracted keywords must match; try a shorter
          question or save more papers.
        </p>
      )}
      {papers.map((p, i) => (
        <article className="dataset-card" key={p.id}>
          <h3>
            [{i + 1}] {p.title}
          </h3>
          <blockquote>
            {p.abstract_text ??
              "No abstract available. Only metadata matched; this record supplies no abstract evidence."}
          </blockquote>
          <p>
            {p.authors.join(", ")} · {p.year ?? "Unknown year"}
          </p>
          {safeUrl(p.landing_url) && (
            <a href={safeUrl(p.landing_url)} target="_blank" rel="noreferrer">
              Inspect source
            </a>
          )}
          <p className="muted">
            {p.metric_source} · Retrieved {p.retrieved_at}
          </p>
        </article>
      ))}
    </section>
  );
}
