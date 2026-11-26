import { useState } from "react";
export function buildQuery(all: string, any: string, exclude: string) {
  const terms = (s: string) =>
    s
      .split(",")
      .map((t) => t.trim())
      .filter(Boolean)
      .map((t) => `"${t.replace(/["\\]/g, " ").trim()}"`);
  const parts = terms(all);
  const options = terms(any);
  if (options.length) parts.push(`(${options.join(" OR ")})`);
  const positive = parts.join(" AND ");
  return positive
    ? `${positive}${terms(exclude)
        .map((t) => ` NOT ${t}`)
        .join("")}`
    : "";
}
export default function KeywordBuilder({
  apply,
}: {
  apply: (s: string) => void;
}) {
  const [all, setAll] = useState("");
  const [any, setAny] = useState("");
  const [exclude, setExclude] = useState("");
  const query = buildQuery(all, any, exclude);
  return (
    <details className="keyword-builder">
      <summary>Combine search terms</summary>
      <p>
        Separate concepts or exact phrases with commas. Boolean matching applies
        to OpenAlex and Europe PMC. Crossref does not support these expressions.
      </p>
      <div className="filters">
        <label>
          All of these concepts
          <input
            value={all}
            onChange={(e) => setAll(e.target.value)}
            placeholder="climate change, biodiversity"
          />
        </label>
        <label>
          Any of these concepts
          <input
            value={any}
            onChange={(e) => setAny(e.target.value)}
            placeholder="forest, woodland"
          />
        </label>
        <label>
          Exclude concepts
          <input
            value={exclude}
            onChange={(e) => setExclude(e.target.value)}
            placeholder="marine"
          />
        </label>
      </div>
      <code>{query || "Add at least one positive concept"}</code>
      <button
        type="button"
        disabled={!query || query.length > 1000}
        onClick={() => apply(query)}
      >
        Use query
      </button>
    </details>
  );
}
