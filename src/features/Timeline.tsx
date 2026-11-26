import { useEffect, useRef, useState } from "react";
import { api } from "../services/api";
import type { Publication } from "../types";
export default function Timeline({ theme = "light" }: { theme?: string }) {
  const [papers, setPapers] = useState<Publication[]>([]);
  const [counts, setCounts] = useState<
    { year: number | null; count: number }[]
  >([]);
  const [total, setTotal] = useState(0);
  const [page, setPage] = useState(1);
  const [error, setError] = useState("");
  const [busy, setBusy] = useState(true);
  const [year, setYear] = useState<number | null>(null);
  const chart = useRef<HTMLDivElement>(null);
  useEffect(() => {
    let current = true;
    api
      .timeline(year, page)
      .then((r) => {
        if (current) {
          setPapers(r.publications);
          setTotal(r.total);
          setError("");
          setCounts(r.years);
        }
      })
      .catch((e) => {
        if (current) setError(String(e));
      })
      .finally(() => {
        if (current) setBusy(false);
      });
    return () => {
      current = false;
    };
  }, [page, year]);
  const years = counts.flatMap((item) =>
    item.year === null ? [] : [item.year],
  );
  useEffect(() => {
    let disposed = false;
    let cleanup = () => {};
    if (chart.current && counts.length)
      void import("plotly.js-basic-dist-min")
        .then(({ default: Plotly }) => {
          if (disposed || !chart.current) return;
          const node = chart.current;
          const known = counts.filter((item) => item.year !== null);
          const x = known.map((item) => item.year!);
          void Plotly.newPlot(
            node,
            [
              {
                type: "bar",
                x,
                y: known.map((item) => item.count),
                marker: { color: "#267e78" },
              },
            ],
            {
              title: { text: "Publications by year — entire library" },
              xaxis: { title: { text: "Publication year" }, dtick: 1 },
              yaxis: { title: { text: "Saved publications" }, dtick: 1 },
              paper_bgcolor: "transparent",
              plot_bgcolor: "transparent",
              font: {
                color: getComputedStyle(document.documentElement)
                  .getPropertyValue("--text")
                  .trim(),
              },
              margin: { t: 50, b: 60, l: 60, r: 20 },
            },
            { responsive: true, displaylogo: false },
          ).catch((e) => setError(String(e)));
          cleanup = () => Plotly.purge(node);
        })
        .catch((e) => setError(String(e)));
    return () => {
      disposed = true;
      cleanup();
    };
  }, [counts, theme]);
  return (
    <section className="research-panel">
      <p>
        Timeline of your entire saved library. The table shows {papers.length}{" "}
        of {total} matching publications on page {page}.{" "}
        {counts.find((item) => item.year === null)?.count ?? 0} saved records
        have no year.
      </p>
      {error && <p role="alert">{error}</p>}
      {busy && <p role="status">Loading timeline…</p>}
      {counts.some((item) => item.year !== null) && (
        <div ref={chart} className="timeline-chart" />
      )}
      <label>
        Filter library by year
        <select
          value={year ?? ""}
          onChange={(e) => {
            setBusy(true);
            setPage(1);
            setYear(e.target.value ? Number(e.target.value) : null);
          }}
        >
          <option value="">All years</option>
          {years.map((y) => (
            <option key={y}>{y}</option>
          ))}
        </select>
      </label>
      <table>
        <thead>
          <tr>
            <th>Year</th>
            <th>Publication</th>
            <th>Citations (provider total)</th>
          </tr>
        </thead>
        <tbody>
          {papers
            .filter((p) => year === null || p.year === year)
            .sort((a, b) => (a.year ?? 9999) - (b.year ?? 9999))
            .map((p) => (
              <tr key={p.id}>
                <td>{p.year ?? "Unknown"}</td>
                <td>{p.title}</td>
                <td title={`${p.metric_source}; ${p.retrieved_at}`}>
                  {p.citations ?? "Unknown"}
                </td>
              </tr>
            ))}
        </tbody>
      </table>
      {!busy && !error && !papers.length && (
        <p>Save publications in Discover to populate your timeline.</p>
      )}
      <div className="toolbar">
        <button
          disabled={busy || page <= 1}
          onClick={() => {
            setBusy(true);
            setPage(page - 1);
          }}
        >
          Previous
        </button>
        <button
          disabled={busy || page * 25 >= total}
          onClick={() => {
            setBusy(true);
            setPage(page + 1);
          }}
        >
          Next
        </button>
      </div>
    </section>
  );
}
