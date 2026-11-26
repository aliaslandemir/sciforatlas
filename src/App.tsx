import ProviderCredentials from "./features/ProviderCredentials";
import DisplayControls from "./components/DisplayControls";
import { useEffect, useRef, useState, type FormEvent } from "react";
import { api, desktopAvailable } from "./services/api";
import {
  initialQuery,
  type Publication,
  type SearchQuery,
  type SearchResult,
} from "./types";
import KeywordBuilder from "./features/KeywordBuilder";
import CitationMap from "./features/CitationMap";
import Timeline from "./features/Timeline";
import Datasets from "./features/Datasets";
import EvidenceSearch from "./features/EvidenceSearch";
import Monitoring from "./features/Monitoring";
import {
  download,
  exportPublications,
  type ExportFormat,
} from "./services/export";
import PublicationDetail from "./components/PublicationDetail";
const navigation = [
  "Discover",
  "Citation Map",
  "Timeline",
  "Library",
  "Datasets",
  "Evidence Search",
  "Monitoring",
  "Settings",
] as const;
type Page = (typeof navigation)[number];
const symbols = ["⌕", "◎", "▥", "▤", "▦", "◇", "◷", "⚙"];
export default function App() {
  const [page, setPage] = useState<Page>("Discover");
  const [collapsed, setCollapsed] = useState(false);
  const [theme, setTheme] = useState(
    () => localStorage.getItem("sciforatlas-theme") ?? "light",
  );
  const [query, setQuery] = useState<SearchQuery>(initialQuery);
  const [submitted, setSubmitted] = useState<SearchQuery>(initialQuery);
  const [result, setResult] = useState<SearchResult | null>(null);
  const [selected, setSelected] = useState<Publication | null>(null);
  const [chosen, setChosen] = useState<Map<string, Publication>>(new Map());
  const [exportFormat, setExportFormat] = useState<ExportFormat>("bib");
  const [seed, setSeed] = useState<Publication | null>(null);
  function togglePaper(p: Publication) {
    setChosen((old) => {
      const next = new Map(old);
      if (next.has(p.id)) next.delete(p.id);
      else next.set(p.id, p);
      return next;
    });
  }
  async function monitorSearch() {
    try {
      await api.saveMonitor({
        id: crypto.randomUUID(),
        query: { ...submitted, snapshot_id: null, page: 1, sort: "date" },
        seen: [],
        checked_at: null,
      });
      setNotice(
        "Search saved. Open Monitoring to record a baseline and check for new papers.",
      );
    } catch (e) {
      setError(String(e));
    }
  }
  const [busy, setBusy] = useState(false);
  const [saving, setSaving] = useState(false);
  const [error, setError] = useState("");
  const [notice, setNotice] = useState("");
  const [searched, setSearched] = useState(false);
  const active = useRef<string | null>(null);
  const generation = useRef(0);
  useEffect(() => {
    document.documentElement.dataset.theme = theme;
    localStorage.setItem("sciforatlas-theme", theme);
  }, [theme]);
  async function load(q: SearchQuery, target: Page = page) {
    const version = ++generation.current;
    const requestId = crypto.randomUUID();
    active.current = requestId;
    setBusy(true);
    setError("");
    setNotice("");
    setSelected(null);
    setSearched(true);
    try {
      const response =
        target === "Library"
          ? await api.library(q.text, q.page)
          : await api.search(q, requestId);
      if (generation.current === version) {
        setResult(response);
        setSubmitted({
          ...q,
          refresh: false,
          snapshot_id: response.snapshot_id ?? null,
        });
      }
    } catch (e) {
      if (generation.current === version) {
        setError(String(e));
        setResult(null);
      }
    } finally {
      if (generation.current === version) {
        setBusy(false);
        active.current = null;
      }
    }
  }
  async function cancel() {
    const id = active.current;
    generation.current++;
    active.current = null;
    setBusy(false);
    setNotice("Search cancelled.");
    if (id && page === "Discover") {
      try {
        await api.cancel(id);
      } catch (e) {
        setError(String(e));
      }
    }
  }
  function navigate(next: Page) {
    if (busy) return;
    generation.current++;
    setPage(next);
    setResult(null);
    setSelected(null);
    setError("");
    setNotice("");
    setSearched(false);
    setQuery(initialQuery);
    if (next === "Library") void load(initialQuery, next);
  }
  async function save(p: Publication) {
    setSaving(true);
    setError("");
    try {
      await api.save(p);
      setNotice("Saved to your local library.");
    } catch (e) {
      setError(String(e));
    } finally {
      setSaving(false);
    }
  }
  async function remove(p: Publication) {
    setSaving(true);
    setError("");
    try {
      await api.remove(p.id);
      setChosen((old) => {
        const next = new Map(old);
        next.delete(p.id);
        return next;
      });
      await load(submitted);
    } catch (e) {
      setError(String(e));
    } finally {
      setSaving(false);
    }
  }
  function submit(e: FormEvent) {
    e.preventDefault();
    void load({ ...query, page: 1 });
  }
  function number(value: string) {
    return value === "" ? null : Number(value);
  }
  const isSearch = page === "Discover" || page === "Library";
  const totalPages = result ? Math.ceil(result.total / result.per_page) : 0;
  return (
    <div className={`app ${collapsed ? "collapsed" : ""}`}>
      <aside className="sidebar">
        <div className="brand">
          <span className="brand-mark">s</span>
          {!collapsed && <span>sciforatlas</span>}
        </div>
        <button
          className="collapse"
          onClick={() => setCollapsed(!collapsed)}
          aria-label={collapsed ? "Expand sidebar" : "Collapse sidebar"}
        >
          {collapsed ? "→" : "←"}
        </button>
        <nav aria-label="Main navigation">
          {navigation.map((item, i) => (
            <button
              key={item}
              title={item}
              aria-current={page === item ? "page" : undefined}
              disabled={busy}
              className={page === item ? "active" : ""}
              onClick={() => navigate(item)}
            >
              <span aria-hidden="true">{symbols[i]}</span>
              {!collapsed && item}
            </button>
          ))}
        </nav>
        <div className="sidebar-bottom">
          {!collapsed && (
            <>
              <span className="status-dot" /> Local-first workspace
            </>
          )}
          <button
            onClick={() => setTheme(theme === "light" ? "dark" : "light")}
            aria-label="Toggle color theme"
          >
            {theme === "light" ? "☾" : "☀"}{" "}
            {!collapsed && (theme === "light" ? "Dark theme" : "Light theme")}
          </button>
        </div>
      </aside>
      <main>
        <header className="topbar">
          <span>
            Workspace <span className="muted">/ {page}</span>
          </span>
          <DisplayControls />
        </header>
        <div className="workspace">
          <div className="page-heading">
            <div>
              <h1>
                {page === "Discover"
                  ? "Discover literature"
                  : page === "Library"
                    ? "Your library"
                    : page}
              </h1>
              <p className="muted">
                {page === "Discover"
                  ? "Search scientific publications and save papers to your library."
                  : page === "Library"
                    ? "Saved metadata and abstracts, searchable offline on this device."
                    : "A local-first workspace for scientific discovery."}
              </p>
            </div>
            {isSearch && (
              <span className="provider-badge">
                <span className="status-dot" />
                {page === "Library"
                  ? "On this device"
                  : query.providers.join(" + ")}
              </span>
            )}
          </div>
          {!desktopAvailable() && (
            <div className="banner">
              Browser preview. Open the desktop app to search databases and use
              your library.
            </div>
          )}
          {error && (
            <div role="alert" className="error">
              {error}
            </div>
          )}
          {notice && (
            <div role="status" className="banner">
              {notice}
            </div>
          )}
          {isSearch ? (
            <>
              <form onSubmit={submit} className="search-card">
                <label htmlFor="search" className="sr-only">
                  {page === "Library"
                    ? "Search library"
                    : "Search publications"}
                </label>
                <div className="search-line">
                  <span aria-hidden="true">⌕</span>
                  <input
                    id="search"
                    placeholder={
                      page === "Library"
                        ? "Search saved titles, authors and abstracts…"
                        : "Keywords, a scientific question, exact phrase, or DOI…"
                    }
                    value={query.text}
                    maxLength={1000}
                    required={page === "Discover"}
                    disabled={busy}
                    onChange={(e) =>
                      setQuery({ ...query, text: e.target.value })
                    }
                  />
                  <button className="primary" disabled={busy}>
                    {busy ? "Searching…" : "Search"}
                  </button>
                  {busy && (
                    <button type="button" onClick={() => void cancel()}>
                      Cancel
                    </button>
                  )}
                </div>
                {page === "Discover" && (
                  <>
                    <div className="search-help">
                      Questions use keyword retrieval. Use uppercase AND, OR,
                      NOT or quotation marks.
                    </div>
                    <KeywordBuilder
                      apply={(text) => setQuery({ ...query, text })}
                    />
                    <details className="database-settings" open>
                      <summary>Databases</summary>
                      <fieldset className="provider-options">
                        <legend>Search databases</legend>
                        {["OpenAlex", "Crossref", "Europe PMC"].map(
                          (provider) => (
                            <label className="check" key={provider}>
                              <input
                                type="checkbox"
                                checked={query.providers.includes(provider)}
                                disabled={
                                  busy ||
                                  (query.providers.length === 1 &&
                                    query.providers.includes(provider))
                                }
                                onChange={(e) =>
                                  setQuery({
                                    ...query,
                                    providers: e.target.checked
                                      ? [...query.providers, provider]
                                      : query.providers.filter(
                                          (p) => p !== provider,
                                        ),
                                  })
                                }
                              />
                              {provider}
                            </label>
                          ),
                        )}
                      </fieldset>
                      <p className="muted">
                        Choose at least one database. OpenAlex and Europe PMC
                        support Boolean searches. Crossref supports plain
                        keywords, but not exact phrases, Boolean, open-access or
                        citation filters. Each database returns up to 300
                        records; duplicates are merged before pagination.
                      </p>
                    </details>
                    <details>
                      <summary>Advanced filters</summary>
                      <div className="filters">
                        <label>
                          From year
                          <input
                            type="number"
                            min="1000"
                            max="3000"
                            value={query.year_from ?? ""}
                            onChange={(e) =>
                              setQuery({
                                ...query,
                                year_from: number(e.target.value),
                              })
                            }
                          />
                        </label>
                        <label>
                          To year
                          <input
                            type="number"
                            min="1000"
                            max="3000"
                            value={query.year_to ?? ""}
                            onChange={(e) =>
                              setQuery({
                                ...query,
                                year_to: number(e.target.value),
                              })
                            }
                          />
                        </label>
                        <label>
                          Min. citations
                          <input
                            type="number"
                            min="0"
                            value={query.min_citations ?? ""}
                            onChange={(e) =>
                              setQuery({
                                ...query,
                                min_citations: number(e.target.value),
                              })
                            }
                          />
                        </label>
                        <label>
                          Max. citations
                          <input
                            type="number"
                            min="0"
                            value={query.max_citations ?? ""}
                            onChange={(e) =>
                              setQuery({
                                ...query,
                                max_citations: number(e.target.value),
                              })
                            }
                          />
                        </label>
                        <label>
                          Sort
                          <select
                            value={query.sort}
                            onChange={(e) =>
                              setQuery({
                                ...query,
                                sort: e.target.value as SearchQuery["sort"],
                              })
                            }
                          >
                            <option value="relevance">Relevance</option>
                            <option value="citations">Most cited</option>
                            <option value="date">Newest</option>
                          </select>
                        </label>
                        <label>
                          Page size
                          <select
                            value={query.per_page}
                            onChange={(e) =>
                              setQuery({
                                ...query,
                                per_page: Number(e.target.value),
                              })
                            }
                          >
                            {[10, 25, 50, 100].map((n) => (
                              <option key={n}>{n}</option>
                            ))}
                          </select>
                        </label>
                        <label className="check">
                          <input
                            type="checkbox"
                            checked={query.open_access}
                            onChange={(e) =>
                              setQuery({
                                ...query,
                                open_access: e.target.checked,
                              })
                            }
                          />{" "}
                          Open access only
                        </label>
                      </div>
                    </details>
                  </>
                )}
              </form>
              {result?.statuses && (
                <div className="provider-status" role="status">
                  {result.statuses.map((status) => (
                    <p key={status.provider}>
                      {status.provider}: {status.error ?? "Available"}
                    </p>
                  ))}
                </div>
              )}
              {page === "Discover" && result && (
                <div className="toolbar">
                  <button disabled={busy} onClick={() => void monitorSearch()}>
                    Monitor this search
                  </button>
                  <button
                    disabled={busy}
                    onClick={() =>
                      void load({
                        ...submitted,
                        page: 1,
                        snapshot_id: null,
                        refresh: true,
                      })
                    }
                  >
                    Refresh from providers
                  </button>
                </div>
              )}
              {page === "Library" && (
                <div className="toolbar">
                  <strong>{chosen.size} selected across pages</strong>
                  <button
                    disabled={!result?.publications.length}
                    onClick={() =>
                      setChosen((old) => {
                        const next = new Map(old);
                        result?.publications.forEach((p) => next.set(p.id, p));
                        return next;
                      })
                    }
                  >
                    Select this page
                  </button>
                  <button
                    disabled={!chosen.size}
                    onClick={() => setChosen(new Map())}
                  >
                    Clear selection
                  </button>
                  <select
                    aria-label="Export format"
                    value={exportFormat}
                    onChange={(e) =>
                      setExportFormat(e.target.value as ExportFormat)
                    }
                  >
                    <option value="bib">BibTeX</option>
                    <option value="ris">RIS</option>
                    <option value="csv">CSV</option>
                    <option value="json">JSON</option>
                  </select>
                  <button
                    disabled={!chosen.size}
                    onClick={() => {
                      void download(
                        `sciforatlas-library.${exportFormat}`,
                        exportPublications([...chosen.values()], exportFormat),
                      )
                        .then((saved) =>
                          setNotice(
                            saved ? "Export saved." : "Export cancelled.",
                          ),
                        )
                        .catch((e) => setError(String(e)));
                    }}
                  >
                    Download selected
                  </button>
                  <button
                    disabled={!chosen.size}
                    onClick={() => navigate("Evidence Search")}
                  >
                    Search selected evidence
                  </button>
                </div>
              )}
              <div
                className={`results-layout ${selected ? "with-detail" : ""}`}
              >
                <section
                  className="results"
                  aria-label="Search results"
                  aria-busy={busy}
                >
                  <div className="section-heading">
                    <h2>
                      {page === "Library"
                        ? "Saved publications"
                        : "Publications"}
                    </h2>
                    <span className="muted">
                      {result
                        ? `${result.total.toLocaleString()} ${page === "Library" ? "saved results (exact)" : result.count_kind === "incomplete" ? "unique retrieved results · incomplete search" : result.count_kind === "exact" ? "unique results (exact snapshot count)" : "results (estimated)"}${result.cached ? " · cached" : ""}`
                        : "Ready to explore"}
                    </span>
                  </div>
                  {busy ? (
                    <div className="empty" role="status">
                      <div className="spinner" />
                      <h3>
                        Searching{" "}
                        {page === "Library"
                          ? "your library"
                          : query.providers.join(", ")}
                        …
                      </h3>
                      <p>You can cancel this search at any time.</p>
                    </div>
                  ) : result && result.publications.length > 0 ? (
                    <>
                      <div className="table-scroll">
                        <table>
                          <thead>
                            <tr>
                              {page === "Library" && <th>Select</th>}
                              <th>Publication</th>
                              <th>Year</th>
                              <th>Citations</th>
                              <th>Access</th>
                              <th>
                                <span className="sr-only">Actions</span>
                              </th>
                            </tr>
                          </thead>
                          <tbody>
                            {result.publications.map((p) => (
                              <tr
                                key={p.id}
                                className={
                                  selected?.id === p.id ? "selected" : ""
                                }
                              >
                                {page === "Library" && (
                                  <td>
                                    <input
                                      type="checkbox"
                                      aria-label={`Select ${p.title}`}
                                      checked={chosen.has(p.id)}
                                      onChange={() => togglePaper(p)}
                                    />
                                  </td>
                                )}
                                <td>
                                  <button
                                    className="title-button"
                                    onClick={() => {
                                      setSelected(p);
                                      setSeed(p);
                                    }}
                                  >
                                    {p.title}
                                  </button>
                                  <p className="authors">
                                    {p.authors.slice(0, 3).join(", ")}
                                    {p.authors.length > 3 ? " et al." : ""}
                                  </p>
                                  <p className="journal">
                                    {p.journal ?? "Journal unavailable"}
                                  </p>
                                </td>
                                <td>{p.year ?? "—"}</td>
                                <td
                                  title={`Source: ${p.metric_source}; retrieved ${p.retrieved_at}`}
                                >
                                  {p.citations?.toLocaleString() ?? "—"}
                                </td>
                                <td>
                                  <span className={p.is_oa ? "oa" : "muted"}>
                                    {p.is_oa === null
                                      ? "Unknown"
                                      : p.is_oa
                                        ? "Open"
                                        : "Other"}
                                  </span>
                                </td>
                                <td>
                                  {page === "Library" ? (
                                    <button
                                      disabled={saving}
                                      onClick={() => void remove(p)}
                                      aria-label={`Remove ${p.title}`}
                                    >
                                      Remove
                                    </button>
                                  ) : (
                                    <button
                                      disabled={saving}
                                      onClick={() => void save(p)}
                                      aria-label={`Save ${p.title}`}
                                    >
                                      Save
                                    </button>
                                  )}
                                </td>
                              </tr>
                            ))}
                          </tbody>
                        </table>
                      </div>
                      <footer className="pagination">
                        <span>
                          Page {result.page} of {totalPages.toLocaleString()}
                        </span>
                        <div>
                          <button
                            disabled={busy || result.page <= 1}
                            onClick={() =>
                              void load({ ...submitted, page: result.page - 1 })
                            }
                          >
                            ← Previous
                          </button>
                          <button
                            disabled={busy || result.page >= totalPages}
                            onClick={() =>
                              void load({ ...submitted, page: result.page + 1 })
                            }
                          >
                            Next →
                          </button>
                        </div>
                      </footer>
                      {page === "Discover" &&
                        result.count_kind === "incomplete" && (
                          <p className="muted footnote">
                            This snapshot is incomplete because a provider
                            failed, a retrieval limit was reached, or reconciled
                            metadata did not satisfy the filters. Refine the
                            query for fuller coverage. Provider-reported total:{" "}
                            {result.provider_total?.toLocaleString() ??
                              "unknown"}{" "}
                            (estimated combined matches; overlap possible).
                          </p>
                        )}
                    </>
                  ) : (
                    <div className="empty">
                      <div className="empty-icon">⌕</div>
                      <h3>
                        {searched
                          ? "No publications to show"
                          : page === "Library"
                            ? "Your research starts here"
                            : "Start with a question"}
                      </h3>
                      <p>
                        {searched
                          ? "Try a different query or wider filters."
                          : page === "Library"
                            ? "Save publications from Discover to find them here."
                            : "Search a topic, phrase or DOI to explore real scientific literature."}
                      </p>
                      {!searched && page === "Discover" && (
                        <div className="suggestions">
                          {[
                            "climate adaptation",
                            '"protein folding"',
                            "quantum computing",
                          ].map((text) => (
                            <button
                              key={text}
                              onClick={() => {
                                setQuery({ ...initialQuery, text });
                                void load({ ...initialQuery, text });
                              }}
                            >
                              {text} ↗
                            </button>
                          ))}
                        </div>
                      )}
                    </div>
                  )}
                </section>
                {selected && (
                  <div>
                    <button
                      disabled={
                        !selected.provider_id.startsWith(
                          "https://openalex.org/W",
                        )
                      }
                      onClick={() => {
                        setSeed(selected);
                        navigate("Citation Map");
                      }}
                    >
                      Explore citations
                    </button>
                    <PublicationDetail
                      publication={selected}
                      close={() => setSelected(null)}
                      save={() => void save(selected)}
                      busy={saving}
                    />
                  </div>
                )}
              </div>
              <p className="footnote muted">
                {page === "Discover"
                  ? "Search queries are sent to the selected providers. Results are deduplicated across the retrieved snapshot, then ranked and paginated. Snapshots expire after one hour or cache eviction; resubmit to refresh. Saved publications stay on this device."
                  : "Offline search covers saved metadata and abstracts."}{" "}
                Missing metadata is shown as —, never as zero.
              </p>
            </>
          ) : page === "Citation Map" ? (
            <CitationMap seed={seed} theme={theme} />
          ) : page === "Timeline" ? (
            <Timeline theme={theme} />
          ) : page === "Datasets" ? (
            <Datasets />
          ) : page === "Evidence Search" ? (
            <EvidenceSearch selection={[...chosen.values()]} />
          ) : page === "Monitoring" ? (
            <Monitoring />
          ) : page === "Settings" ? (
            <section className="settings">
              <h2>Workspace preferences</h2>
              <label>
                Appearance
                <select
                  value={theme}
                  onChange={(e) => setTheme(e.target.value)}
                >
                  <option value="light">Light</option>
                  <option value="dark">Dark</option>
                </select>
              </label>
              <h3>Privacy & storage</h3>
              <p>
                No telemetry. No AI uploads. Selected publication and dataset
                providers receive your searches; citation exploration sends
                OpenAlex work identifiers. The desktop application stores saved
                metadata and a one-hour search cache in its application-data
                directory.
              </p>
              <p>
                Search results are cached for up to one hour; citation data for
                up to 24 hours. Saved papers remain in your library. You can use
                the library offline.
              </p>
              <ProviderCredentials />
            </section>
          ) : null}
        </div>
      </main>
    </div>
  );
}
