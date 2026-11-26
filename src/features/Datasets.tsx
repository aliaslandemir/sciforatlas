import { useEffect, useRef, useState } from "react";
import { api, safeUrl } from "../services/api";
import type { DatasetResult } from "../types";
export default function Datasets() {
  const [text, setText] = useState("");
  const [provider, setProvider] = useState("DataCite");
  const [submitted, setSubmitted] = useState({
    text: "",
    provider: "DataCite",
  });
  const [result, setResult] = useState<DatasetResult | null>(null);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState("");
  const generation = useRef(0);
  useEffect(
    () => () => {
      generation.current++;
    },
    [],
  );
  async function search(page = 1, q = { text, provider }) {
    const version = ++generation.current;
    setBusy(true);
    setError("");
    try {
      const r = await api.datasets(q.text, q.provider, page);
      if (version === generation.current) {
        setResult(r);
        setSubmitted(q);
      }
    } catch (e) {
      if (version === generation.current) {
        setError(String(e));
        setResult(null);
      }
    } finally {
      if (version === generation.current) setBusy(false);
    }
  }
  return (
    <section className="research-panel">
      <p>
        Search dataset records by keywords, Boolean expressions, or DOI. Your
        query goes to the selected repository. Repository links provide license
        and download options.
      </p>
      <form
        className="search-line"
        onSubmit={(e) => {
          e.preventDefault();
          void search();
        }}
      >
        <input
          aria-label="Search datasets"
          value={text}
          onChange={(e) => setText(e.target.value)}
          placeholder="Dataset keywords or DOI"
          maxLength={1000}
          required
        />
        <select
          aria-label="Dataset provider"
          value={provider}
          onChange={(e) => setProvider(e.target.value)}
        >
          <option>DataCite</option>
          <option>Zenodo</option>
        </select>
        <button disabled={busy}>Search datasets</button>
        {busy && (
          <button
            type="button"
            onClick={() => {
              generation.current++;
              setBusy(false);
            }}
          >
            Cancel view
          </button>
        )}
      </form>
      {error && <p role="alert">{error}</p>}
      {busy && <p role="status">Searching datasets…</p>}
      {result && (
        <>
          <p>
            {result.total.toLocaleString()} records · {submitted.provider} ·
            Page {result.page}
          </p>
          {result.datasets.length === 0 && (
            <p>No datasets found. Try fewer concepts.</p>
          )}
          {result.datasets.map((d) => (
            <article className="dataset-card" key={d.id}>
              <h2>{d.title}</h2>
              <p>
                {d.authors.join(", ") || "Authors unavailable"} ·{" "}
                {d.year ?? "Year unavailable"}
              </p>
              <p>
                {d.repository ?? "Repository unavailable"} · DOI:{" "}
                {d.doi ?? "Unavailable"}
              </p>
              <p>
                License:{" "}
                {d.license ?? "Not supplied — inspect repository before reuse"}
              </p>
              <p>
                Formats: {d.formats.join(", ") || "Not supplied"} · Sizes:{" "}
                {d.sizes.join(", ") || "Not supplied"}
              </p>
              {d.description && (
                <details>
                  <summary>Description</summary>
                  <p className="abstract">{d.description}</p>
                </details>
              )}
              {d.related_identifiers.length > 0 && (
                <details>
                  <summary>Provider-reported relationships</summary>
                  {d.related_identifiers.map((id, i) => (
                    <p key={i}>{id}</p>
                  ))}
                </details>
              )}
              {safeUrl(d.url) && (
                <a href={safeUrl(d.url)} target="_blank" rel="noreferrer">
                  Open dataset record
                </a>
              )}
              <p className="muted">
                Source: {d.source} · Retrieved {d.retrieved_at}
              </p>
            </article>
          ))}
          <div className="toolbar">
            <button
              disabled={busy || result.page === 1}
              onClick={() => void search(result.page - 1, submitted)}
            >
              Previous
            </button>
            <button
              disabled={
                busy || result.page >= 100 || result.page * 25 >= result.total
              }
              onClick={() => void search(result.page + 1, submitted)}
            >
              Next
            </button>
          </div>
        </>
      )}
    </section>
  );
}
