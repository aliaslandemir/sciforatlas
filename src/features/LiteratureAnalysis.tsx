import { useEffect, useState } from "react";
import { desktopAvailable } from "../services/api";
import { download } from "../services/export";
import {
  literature,
  articleCsv,
  csv,
  type Article,
  type Collection,
  type Progress,
} from "../services/literature";
import LiteratureCharts from "./LiteratureCharts";
export default function LiteratureAnalysis() {
  const [tab, setTab] = useState("Documents"),
    [input, setInput] = useState(""),
    [output, setOutput] = useState("");
  const [recursive, setRecursive] = useState(false),
    [convert, setConvert] = useState(false),
    [references, setReferences] = useState(false),
    [stopwords, setStopwords] = useState(""),
    [sections, setSections] = useState("");
  const [busy, setBusy] = useState(false),
    [error, setError] = useState(""),
    [progress, setProgress] = useState<Progress | null>(null),
    [data, setData] = useState<Collection | null>(null),
    [article, setArticle] = useState<Article | null>(null);
  const [filter, setFilter] = useState(""),
    [top, setTop] = useState(20),
    [metric, setMetric] = useState<
      "frequency" | "documents" | "per_1000" | "tf_idf"
    >("per_1000");
  useEffect(() => {
    if (!desktopAvailable()) return;
    let active = true;
    void Promise.all([literature.result(), literature.progress()])
      .then(([result, p]) => {
        if (active) {
          setData(result);
          setProgress(p);
          setBusy(p.running);
        }
      })
      .catch((e) => {
        if (active) setError(String(e));
      });
    return () => {
      active = false;
    };
  }, []);
  useEffect(() => {
    if (!busy) return;
    let active = true;
    const timer = setInterval(() => {
      void literature
        .progress()
        .then((p) => {
          if (active) {
            setProgress(p);
            if (!p.running) {
              setBusy(false);
              void literature
                .result()
                .then((r) => {
                  if (active) setData(r);
                })
                .catch((e) => {
                  if (active) setError(String(e));
                });
            }
          }
        })
        .catch((e) => {
          if (active) setError(String(e));
        });
    }, 500);
    return () => {
      active = false;
      clearInterval(timer);
    };
  }, [busy]);
  async function choose(out: boolean) {
    try {
      const path = await literature.folder(out);
      if (path) (out ? setOutput : setInput)(path);
    } catch (e) {
      setError(String(e));
    }
  }
  async function run() {
    setBusy(true);
    setError("");
    setArticle(null);
    try {
      setData(
        await literature.run({
          recursive,
          convert,
          include_references: references,
          stopwords: stopwords.split(/[\s,;]+/).filter(Boolean),
          sections: sections
            .split(";")
            .map((s) => s.trim())
            .filter(Boolean),
        }),
      );
      setProgress(await literature.progress());
    } catch (e) {
      setError(String(e));
    } finally {
      setBusy(false);
    }
  }
  async function show(id: string) {
    try {
      setArticle(await literature.article(id));
    } catch (e) {
      setError(String(e));
    }
  }
  function save(name: string, content: string) {
    void download(`sciforatlas-${name}`, content).catch((e) =>
      setError(String(e)),
    );
  }
  return (
    <section className="research-panel literature">
      <p>
        Local, deterministic analysis. Documents stay on this device. Extracted
        passages are not scientific interpretations.
      </p>
      <div
        className="toolbar"
        role="tablist"
        aria-label="Literature Analysis subsections"
      >
        {["Documents", "Article Analysis", "Collection Analysis"].map(
          (name) => (
            <button
              key={name}
              role="tab"
              aria-selected={tab === name}
              onClick={() => setTab(name)}
            >
              {name}
            </button>
          ),
        )}
      </div>
      {error && <p role="alert">{error}</p>}
      {!desktopAvailable() && (
        <p>Open the desktop application to select and analyze local folders.</p>
      )}
      {tab === "Documents" && (
        <>
          <h2>Documents</h2>
          <div className="toolbar">
            <button
              disabled={busy || !desktopAvailable()}
              onClick={() => void choose(false)}
            >
              Select input folder
            </button>
            <span>{input || "No folder selected"}</span>
            <button
              disabled={busy || !desktopAvailable()}
              onClick={() => void choose(true)}
            >
              Select output folder
            </button>
            <span>{output || "No output folder selected"}</span>
          </div>
          <label>
            <input
              type="checkbox"
              checked={recursive}
              onChange={(e) => setRecursive(e.target.checked)}
              disabled={busy}
            />{" "}
            Include subfolders
          </label>
          <label>
            <input
              type="checkbox"
              checked={convert}
              onChange={(e) => setConvert(e.target.checked)}
              disabled={busy}
            />{" "}
            Convert PDFs to Markdown before analysis
          </label>
          <label>
            <input
              type="checkbox"
              checked={references}
              onChange={(e) => setReferences(e.target.checked)}
              disabled={busy}
            />{" "}
            Include bibliography in text statistics
          </label>
          <label>
            Custom stopwords
            <input
              value={stopwords}
              onChange={(e) => setStopwords(e.target.value)}
              disabled={busy}
              placeholder="Comma or space separated"
            />
          </label>
          <label>
            Sections to analyze
            <input
              value={sections}
              onChange={(e) => setSections(e.target.value)}
              disabled={busy}
              placeholder="All sections; or semicolon-separated heading names"
            />
          </label>
          <p>
            Up to 1,000 files / 256 MiB per run; 32 MiB per file; two workers.
            Original PDFs and existing output files are preserved. Scanned PDFs
            require OCR, which is not included. Existing Markdown can be
            analyzed directly.
          </p>
          <button
            disabled={busy || !input || (convert && !output)}
            onClick={() => void run()}
          >
            Scan and analyze
          </button>
        </>
      )}
      {busy && (
        <button
          onClick={() =>
            void literature.cancel().catch((e) => setError(String(e)))
          }
        >
          Cancel processing
        </button>
      )}
      {progress && (
        <div role="status">
          <progress
            value={progress.completed}
            max={Math.max(1, progress.total)}
          />
          <p>
            {progress.completed} / {progress.total} documents ·{" "}
            {progress.converted} converted · {progress.cached} cache hits
            {progress.cancelled ? " · Cancelled (partial results)" : ""}
          </p>
          <p>
            {progress.elapsed_ms} ms elapsed · PDF {progress.conversion_ms} ms ·
            article {progress.article_ms} ms · collection{" "}
            {progress.collection_ms} ms. Worker times may overlap.
          </p>
          {progress.errors.length > 0 && (
            <details>
              <summary>{progress.errors.length} document errors</summary>
              <ul>
                {progress.errors.map((s, i) => (
                  <li key={i}>{s}</li>
                ))}
              </ul>
            </details>
          )}
        </div>
      )}
      {tab !== "Documents" && (
        <>
          <label>
            Search results
            <input value={filter} onChange={(e) => setFilter(e.target.value)} />
          </label>
          <label>
            Top N
            <select
              value={top}
              onChange={(e) => setTop(Number(e.target.value))}
            >
              {[10, 20, 30, 50].map((n) => (
                <option key={n}>{n}</option>
              ))}
            </select>
          </label>
        </>
      )}
      {!!data?.warnings?.length && (
        <details>
          <summary>Extraction quality notices ({data.warnings.length})</summary>
          <ul>
            {data.warnings.map((w, i) => (
              <li key={i}>{w}</li>
            ))}
          </ul>
        </details>
      )}
      {data?.incomplete && (
        <details>
          <summary>
            Partial analysis: cancelled, unreadable pages, or documents failed (
            {data.errors.length} errors)
          </summary>
          <ul>
            {data.errors.map((error, i) => (
              <li key={i}>{error}</li>
            ))}
          </ul>
        </details>
      )}
      {data && tab !== "Documents" && (
        <p>
          Saved analysis settings: bibliography{" "}
          {data.options.include_references ? "included" : "excluded"}; sections:{" "}
          {data.options.sections.join("; ") || "all"}; custom stopwords:{" "}
          {data.options.stopwords.join(", ") || "none"}.
        </p>
      )}
      {tab === "Article Analysis" && (
        <>
          <h2>Article Analysis</h2>
          <label>
            Article
            <select
              value={article?.id ?? ""}
              onChange={(e) => void show(e.target.value)}
            >
              <option value="">Select an analyzed article</option>
              {data?.articles
                .filter((a) =>
                  (a.title ?? a.source)
                    .toLowerCase()
                    .includes(filter.toLowerCase()),
                )
                .map((a) => (
                  <option key={a.id} value={a.id}>
                    {a.title ?? a.source}
                  </option>
                ))}
            </select>
          </label>
          {article && (
            <>
              <div className="toolbar">
                <button
                  onClick={() =>
                    save("article.json", JSON.stringify(article, null, 2))
                  }
                >
                  Export article JSON
                </button>
                <button
                  onClick={() => save("article.csv", articleCsv(article))}
                >
                  Export article CSV
                </button>
              </div>
              <h3>{article.title ?? "Title unavailable"}</h3>
              {!!article.warnings?.length && (
                <div role="status">
                  <h4>Extraction quality</h4>
                  <ul>
                    {article.warnings.map((w) => (
                      <li key={w}>{w}</li>
                    ))}
                  </ul>
                </div>
              )}
              <p>
                {article.source} · Analyzed {article.analyzed_at}
              </p>
              <dl>
                <dt>DOI</dt>
                <dd>{article.doi ?? "Unavailable"}</dd>
                <dt>Authors (source front matter)</dt>
                <dd>{article.authors.join("; ") || "Unavailable"}</dd>
                <dt>Publication year</dt>
                <dd>{article.year ?? "Unavailable"}</dd>
                <dt>Author keywords</dt>
                <dd>{article.author_keywords.join(", ") || "Unavailable"}</dd>
                <dt>Candidate keywords (collection TF-IDF)</dt>
                <dd>
                  {article.candidate_keywords
                    .slice(0, top)
                    .map(([s, n]) => `${s} (${n.toFixed(4)})`)
                    .join(", ") || "Unavailable"}
                </dd>
                <dt>Words / unique words</dt>
                <dd>
                  {article.statistics.words} / {article.statistics.unique_words}
                </dd>
                <dt>Cited DOIs</dt>
                <dd>{article.cited_dois.join("; ") || "Unavailable"}</dd>
              </dl>
              {Object.entries(article.fields).map(([name, passages]) => (
                <details key={name}>
                  <summary>
                    {name} ({passages.length})
                  </summary>
                  {passages.length ? (
                    passages.map((p, i) => (
                      <blockquote key={i}>
                        <p>{p.text}</p>
                        <cite>
                          {p.section}, source line {p.line}
                        </cite>
                      </blockquote>
                    ))
                  ) : (
                    <p>Unavailable: no reliable passage identified.</p>
                  )}
                </details>
              ))}
              {Object.entries({
                "Whole article": article.statistics,
                ...article.section_statistics,
              }).map(([name, stats]) => (
                <details key={name}>
                  <summary>
                    {name}: {stats.words} words
                  </summary>
                  {(["terms", "bigrams", "trigrams"] as const).map((kind) => (
                    <div key={kind}>
                      <h4>{kind}</h4>
                      <p>
                        {Object.entries(stats[kind])
                          .filter(([s]) => s.includes(filter.toLowerCase()))
                          .sort((a, b) => b[1] - a[1])
                          .slice(0, top)
                          .map(([s, n]) => `${s}: ${n}`)
                          .join(" · ") || "Unavailable"}
                      </p>
                    </div>
                  ))}
                </details>
              ))}
            </>
          )}
        </>
      )}
      {tab === "Collection Analysis" && (
        <>
          <h2>Collection Analysis</h2>
          {data ? (
            <>
              <p>
                {data.articles.length} unique articles ·{" "}
                {data.duplicates.length} duplicates excluded. Frequencies per
                1,000 words are averaged equally across articles. Similarity
                describes wording, not agreement; zero-text pairs have score
                zero. Matrices store at most 100 articles and display at most
                30.
              </p>
              <div className="toolbar">
                <button
                  onClick={() =>
                    save("collection.json", JSON.stringify(data, null, 2))
                  }
                >
                  Export collection JSON
                </button>
                <button
                  onClick={() =>
                    save(
                      "collection.csv",
                      csv([
                        [
                          "Type",
                          "Term",
                          "Occurrences",
                          "Documents",
                          "Mean per 1000 words",
                          "TF-IDF",
                        ],
                        ...data.terms.map((t) => [
                          "term",
                          t.term,
                          t.frequency,
                          t.documents,
                          t.per_1000,
                          t.tf_idf,
                        ]),
                        ...data.phrases.map((t) => [
                          "phrase",
                          t.term,
                          t.frequency,
                          t.documents,
                          t.per_1000,
                          t.tf_idf,
                        ]),
                      ]),
                    )
                  }
                >
                  Export frequencies CSV
                </button>
              </div>
              <label>
                Frequency measure
                <select
                  value={metric}
                  onChange={(e) => setMetric(e.target.value as typeof metric)}
                >
                  <option value="per_1000">
                    Mean occurrences per 1,000 words
                  </option>
                  <option value="frequency">Total occurrences</option>
                  <option value="documents">Document frequency</option>
                  <option value="tf_idf">Mean TF-IDF importance</option>
                </select>
              </label>
              <LiteratureCharts
                data={data}
                top={top}
                filter={filter}
                metric={metric}
              />
              {(["keywords", "authors", "cited_dois"] as const).map((key) => (
                <details key={key}>
                  <summary>{key} document frequency</summary>
                  <button
                    onClick={() =>
                      save(
                        `${key.replaceAll("_", "-")}.csv`,
                        csv([[key, "Documents"], ...data[key]]),
                      )
                    }
                  >
                    CSV
                  </button>
                  <ul>
                    {data[key]
                      .filter(([s]) =>
                        s.toLowerCase().includes(filter.toLowerCase()),
                      )
                      .slice(0, top)
                      .map(([s, n]) => (
                        <li key={s}>
                          {s}: {n}
                        </li>
                      ))}
                  </ul>
                </details>
              ))}
              <details>
                <summary>Excluded duplicate files</summary>
                <ul>
                  {data.duplicates.map((s) => (
                    <li key={s}>{s}</li>
                  ))}
                </ul>
              </details>
            </>
          ) : (
            <p>Select a folder and run document analysis first.</p>
          )}
        </>
      )}
    </section>
  );
}
