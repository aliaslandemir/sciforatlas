import { useEffect, useRef, useState } from "react";
import type { CitationGraph, Publication } from "../types";
import { api } from "../services/api";
import PublicationDetail from "../components/PublicationDetail";
import CitationTimeline from "./CitationTimeline";
import { useGraphAnalysis } from "../hooks/useGraphAnalysis";
import CitationInsights, { ResearchMetrics } from "./CitationInsights";
import { download, graphML } from "../services/export";
export default function CitationMap({
  seed,
  theme = "light",
}: {
  seed: Publication | null;
  theme?: string;
}) {
  const [id, setId] = useState(
    seed?.provider_id.startsWith("https://openalex.org/W")
      ? seed.provider_id
      : "",
  );
  const [view, setView] = useState("timeline");
  const [options, setOptions] = useState({
    direction: "references",
    depth: 2,
    max_nodes: 100,
    max_edges: 500,
    request_budget: 8,
  });
  const activeRequest = useRef<string | null>(null);
  const [community, setCommunity] = useState("");
  const [topic, setTopic] = useState("");
  const [year, setYear] = useState("");
  const [graph, setGraph] = useState<CitationGraph | null>(null);
  const [selected, setSelected] = useState<Publication | null>(null);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState("");
  const [notice, setNotice] = useState("");
  const analysis = useGraphAnalysis(graph);
  const visible = graph
    ? {
        ...graph,
        publications: graph.publications.filter(
          (p) =>
            (!community ||
              analysis?.communities.get(p.id) === Number(community)) &&
            (!topic || analysis?.topics.get(p.id) === Number(topic)) &&
            (!year || String(p.year ?? "unknown") === year),
        ),
      }
    : null;
  const container = useRef<HTMLDivElement>(null);
  const network = useRef<import("cytoscape").Core | null>(null);
  const generation = useRef(0);
  useEffect(
    () => () => {
      generation.current++;
      if (activeRequest.current)
        void api
          .cancel(activeRequest.current)
          .catch(() =>
            console.warn(
              "Could not confirm citation cancellation after leaving the view.",
            ),
          );
    },
    [],
  );
  useEffect(() => {
    let destroyed = false;
    let cleanup = () => {};
    if (view === "network" && graph && container.current)
      void import("cytoscape")
        .then(({ default: cytoscape }) => {
          if (destroyed || !container.current) return;
          const shown = graph.publications.filter(
            (p) =>
              (!community ||
                analysis?.communities.get(p.id) === Number(community)) &&
              (!topic || analysis?.topics.get(p.id) === Number(topic)) &&
              (!year || String(p.year ?? "unknown") === year),
          );
          const years = [...new Set(shown.map((p) => p.year))].sort(
            (a, b) => (a ?? Infinity) - (b ?? Infinity),
          );
          const rows = new Map<number | null, number>();
          const colors = [
            "#16766e",
            "#6655a8",
            "#a65d21",
            "#286aa0",
            "#a33664",
            "#5a7526",
          ];
          const cy = cytoscape({
            container: container.current,
            elements: [
              ...shown.map((p) => {
                const row = rows.get(p.year) ?? 0;
                rows.set(p.year, row + 1);
                return {
                  data: {
                    id: p.id,
                    border:
                      p.id === (graph.seed_id ?? graph.publications[0]?.id)
                        ? 4
                        : 0,
                    label: `${p.year ?? "Unknown year"} · ${p.title}`,
                    color:
                      colors[
                        ((analysis?.communities.get(p.id) ?? 1) - 1) %
                          colors.length
                      ],
                    size: 24 + 80 * Math.sqrt(analysis?.scores.get(p.id) ?? 0),
                  },
                  position: { x: years.indexOf(p.year) * 300, y: row * 160 },
                };
              }),
              ...graph.edges
                .filter(
                  (e) =>
                    shown.some((p) => p.id === e.source) &&
                    shown.some((p) => p.id === e.target),
                )
                .map((e, i) => ({
                  data: { id: `edge${i}`, source: e.source, target: e.target },
                })),
            ],
            layout: { name: "preset", padding: 60 },
            style: [
              {
                selector: "node",
                style: {
                  label: "data(label)",
                  "font-size": 14,
                  "border-width": "data(border)",
                  "border-color": "#e3a227",
                  "text-wrap": "wrap",
                  "text-max-width": "220px",
                  "background-color": "data(color)",
                  width: "data(size)",
                  height: "data(size)",
                  color: getComputedStyle(document.documentElement)
                    .getPropertyValue("--text")
                    .trim(),
                },
              },
              {
                selector: "edge",
                style: {
                  "target-arrow-shape": "triangle",
                  "curve-style": "bezier",
                  width: 1.5,
                  "line-color": "#91a6ac",
                  "target-arrow-color": "#91a6ac",
                },
              },
            ],
          });
          network.current = cy;
          const focus =
            shown.find(
              (p) => p.id === (graph.seed_id ?? graph.publications[0]?.id),
            ) ?? shown[0];
          if (focus && cy.zoom() < 0.8) {
            cy.zoom(0.8);
            cy.center(cy.getElementById(focus.id));
          }
          cy.on("tap", "node", (e) =>
            setSelected(
              graph.publications.find((p) => p.id === e.target.id()) ?? null,
            ),
          );
          cleanup = () => {
            if (network.current === cy) network.current = null;
            cy.destroy();
          };
        })
        .catch((e) => setError(String(e)));
    return () => {
      destroyed = true;
      cleanup();
    };
  }, [graph, view, analysis, community, topic, year, theme]);
  async function explore(work = id, expand = false) {
    const version = ++generation.current;
    const requestId = crypto.randomUUID();
    activeRequest.current = requestId;
    setBusy(true);
    setError("");
    try {
      const response = await api.graph(
        work,
        options,
        expand ? (graph?.session_id ?? null) : null,
        requestId,
      );
      if (version === generation.current) {
        setGraph(response);
        setId(work);
        setSelected(
          response.publications.find((p) => p.provider_id === work) ??
            response.publications[0] ??
            null,
        );
        setCommunity("");
        setTopic("");
        setYear("");
      }
    } catch (e) {
      if (version === generation.current) setError(String(e));
    } finally {
      if (version === generation.current) {
        setBusy(false);
        activeRequest.current = null;
      }
    }
  }
  const scores = analysis?.scores ?? new Map<string, number>();
  return (
    <section className="research-panel">
      <p>
        Explore references, citing papers or both with limited exploration. Each
        operation visits up to the chosen depth and loads one 20-paper neighbor
        page per visited paper/direction. Expand a selected paper to continue
        its next page and keep the assessed paper and existing network. Cached
        provider data lasts up to 24 hours; resumable networks last one hour.
        Columns in the network are ordered by publication year, with gaps not to
        scale; colors show citation communities and node size shows PageRank.
      </p>
      <form
        className="search-line"
        onSubmit={(e) => {
          e.preventDefault();
          void explore();
        }}
      >
        <input
          aria-label="OpenAlex work ID"
          placeholder="OpenAlex W identifier (or select a paper in Discover)"
          required
          value={id}
          onChange={(e) => setId(e.target.value)}
        />
        <select
          aria-label="Citation direction"
          value={options.direction}
          disabled={busy}
          onChange={(e) =>
            setOptions({ ...options, direction: e.target.value })
          }
        >
          <option value="references">References</option>
          <option value="citations">Citing publications</option>
          <option value="both">Both directions</option>
        </select>
        <button disabled={busy}>Explore</button>
        {busy && (
          <button
            type="button"
            onClick={() => {
              generation.current++;
              if (activeRequest.current)
                void api
                  .cancel(activeRequest.current)
                  .catch((e) => setError(String(e)));
              activeRequest.current = null;
              setBusy(false);
            }}
          >
            Cancel view
          </button>
        )}
      </form>
      <div className="filters citation-budgets">
        {(
          [
            { key: "depth", label: "Exploration depth", min: 1, max: 4 },
            { key: "max_nodes", label: "Maximum papers", min: 2, max: 500 },
            { key: "max_edges", label: "Maximum edges", min: 1, max: 2000 },
            {
              key: "request_budget",
              label: "API request budget",
              min: 1,
              max: 30,
            },
          ] as const
        ).map((field) => (
          <label key={field.key}>
            {field.label}
            <input
              type="number"
              min={field.min}
              max={field.max}
              disabled={busy}
              value={options[field.key]}
              onChange={(e) =>
                setOptions({ ...options, [field.key]: Number(e.target.value) })
              }
            />
          </label>
        ))}
      </div>
      <p className="muted">
        Request budgets apply per operation and count every HTTP attempt,
        including retries. Cache hits are free. Exploration is a bounded sample,
        not a complete history.
      </p>
      {error && <p role="alert">{error}</p>}
      {notice && <p role="status">{notice}</p>}
      {busy && <p role="status">Loading citation neighborhood…</p>}
      {graph && (
        <>
          <p>
            {graph.publications.length} nodes · {graph.edges.length} directed
            edges
            {graph.truncated ? " · Limit reached; only a subset is shown." : ""}
          </p>
          <p role="status">
            This operation: {graph.requests_used ?? 0} API attempts ·{" "}
            {graph.cache_hits ?? 0} cache hits.
          </p>
          {graph.warnings?.map((warning) => (
            <p role="status" key={warning}>
              {warning}
            </p>
          ))}
          <CitationInsights analysis={analysis} onSelect={setSelected} />
          <div className="filters">
            <label>
              Publication year
              <select value={year} onChange={(e) => setYear(e.target.value)}>
                <option value="">All years</option>
                {[...new Set(graph.publications.map((p) => p.year))]
                  .sort((a, b) => (a ?? Infinity) - (b ?? Infinity))
                  .map((y) => (
                    <option key={String(y)} value={y ?? "unknown"}>
                      {y ?? "Unknown year"}
                    </option>
                  ))}
              </select>
            </label>
            <label>
              Citation community
              <select
                value={community}
                onChange={(e) => setCommunity(e.target.value)}
              >
                <option value="">All communities</option>
                {analysis?.communityGroups.map((g) => (
                  <option key={g.id} value={g.id}>
                    {g.id} · {g.label}
                  </option>
                ))}
              </select>
            </label>
            <label>
              Text topic cluster
              <select value={topic} onChange={(e) => setTopic(e.target.value)}>
                <option value="">All topics</option>
                {analysis?.topicGroups.map((g) => (
                  <option key={g.id} value={g.id}>
                    {g.id || "Unavailable"} · {g.label}
                  </option>
                ))}
              </select>
            </label>
          </div>
          <button
            onClick={() => {
              void download(
                "sciforatlas-graph.json",
                JSON.stringify(graph, null, 2),
                "application/json",
              )
                .then((saved) =>
                  setNotice(saved ? "Graph exported." : "Export cancelled."),
                )
                .catch((e) => setError(String(e)));
            }}
          >
            Export graph JSON
          </button>
          <button
            onClick={() => {
              void download("sciforatlas-graph.graphml", graphML(graph))
                .then((saved) =>
                  setNotice(saved ? "Graph exported." : "Export cancelled."),
                )
                .catch((e) => setError(String(e)));
            }}
          >
            Export GraphML
          </button>
          <div
            className="citation-view-controls"
            role="group"
            aria-label="Citation view"
          >
            <button
              aria-pressed={view === "timeline"}
              onClick={() => setView("timeline")}
            >
              Timeline
            </button>
            <button
              aria-pressed={view === "network"}
              onClick={() => setView("network")}
            >
              Network
            </button>
          </div>
          {view === "network" && (
            <div
              className="citation-view-controls"
              role="group"
              aria-label="Network navigation"
            >
              <button
                onClick={() => {
                  const cy = network.current;
                  if (cy) cy.zoom(cy.zoom() * 1.25);
                }}
              >
                Zoom in
              </button>
              <button
                onClick={() => {
                  const cy = network.current;
                  if (cy) cy.zoom(cy.zoom() / 1.25);
                }}
              >
                Zoom out
              </button>
              <button onClick={() => network.current?.fit(undefined, 40)}>
                Fit whole network
              </button>
              <button
                onClick={() => {
                  const cy = network.current;
                  const anchor = graph.seed_id ?? graph.publications[0]?.id;
                  if (cy && anchor && cy.getElementById(anchor).length) {
                    cy.zoom(1);
                    cy.center(cy.getElementById(anchor));
                  }
                }}
              >
                Focus assessed paper
              </button>
            </div>
          )}
          <div className="results-layout with-detail">
            {view === "timeline" ? (
              <CitationTimeline
                graph={graph}
                visibleIds={new Set(visible?.publications.map((p) => p.id))}
                analysis={analysis}
                selected={selected}
                onSelect={setSelected}
              />
            ) : (
              <div
                ref={container}
                className="citation-canvas"
                aria-label="Interactive citation map"
              />
            )}
            {selected && (
              <div>
                <p>
                  Neighborhood PageRank: {scores.get(selected.id)?.toFixed(4)}.
                  This score describes the displayed subset, not the global
                  citation count.
                </p>
                <button
                  disabled={busy}
                  onClick={() => void explore(selected.provider_id, true)}
                >
                  Expand selected paper
                </button>
                <ResearchMetrics paper={selected} />
                <PublicationDetail
                  publication={selected}
                  close={() => setSelected(null)}
                  busy={busy}
                  save={() => {
                    void api
                      .save(selected)
                      .then(() => setNotice("Saved to library."))
                      .catch((e) => setError(String(e)));
                  }}
                />
              </div>
            )}
          </div>
          <details>
            <summary>Accessible publication list</summary>
            {visible?.publications.map((p) => (
              <p key={p.id}>
                <button onClick={() => setSelected(p)}>{p.title}</button>
              </p>
            ))}
          </details>
        </>
      )}
    </section>
  );
}
