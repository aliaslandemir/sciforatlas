import { useEffect, useRef, useState } from "react";
import { api } from "../services/api";
import type { Monitor, Publication } from "../types";
export default function Monitoring() {
  const [monitors, setMonitors] = useState<Monitor[]>([]);
  const [error, setError] = useState("");
  const [busy, setBusy] = useState(false);
  const [notice, setNotice] = useState("");
  const [fresh, setFresh] = useState<Publication[]>([]);
  const mounted = useRef(true);
  useEffect(() => {
    mounted.current = true;
    api
      .monitors()
      .then((r) => {
        if (mounted.current) setMonitors(r);
      })
      .catch((e) => {
        if (mounted.current) setError(String(e));
      });
    return () => {
      mounted.current = false;
    };
  }, []);
  async function refresh(m: Monitor) {
    setBusy(true);
    setError("");
    setNotice("");
    try {
      const r = await api.search(
        { ...m.query, snapshot_id: null, page: 1, sort: "date" },
        crypto.randomUUID(),
      );
      if (r.statuses?.some((s) => s.error))
        throw new Error(
          "Some providers failed. Baseline was preserved. Retry or narrow the saved search.",
        );
      const found = r.publications.filter(
        (p) => !m.seen.includes(p.doi ?? p.provider_id),
      );
      const updated = {
        ...m,
        seen: [
          ...new Set([
            ...r.publications.map((p) => p.doi ?? p.provider_id),
            ...m.seen,
          ]),
        ].slice(0, 1000),
        checked_at: new Date().toISOString(),
      };
      await api.saveMonitor(updated);
      if (mounted.current) {
        setMonitors((items) =>
          items.map((item) => (item.id === m.id ? updated : item)),
        );
        setFresh(m.checked_at ? found : []);
        setNotice(
          m.checked_at
            ? `${found.length} previously unseen records in the newest result page${r.cached ? " (cached up to one hour)" : ""}.`
            : `Baseline recorded: ${r.publications.length} records. Refresh later to compare.`,
        );
      }
    } catch (e) {
      if (mounted.current) setError(String(e));
    } finally {
      if (mounted.current) setBusy(false);
    }
  }
  async function remove(id: string) {
    setBusy(true);
    try {
      await api.removeMonitor(id);
      if (mounted.current)
        setMonitors((items) => items.filter((m) => m.id !== id));
    } catch (e) {
      if (mounted.current) setError(String(e));
    } finally {
      if (mounted.current) setBusy(false);
    }
  }
  return (
    <section className="research-panel">
      <p>
        Save a search from Discover, then choose “Check now” to look for new
        papers. Checks compare the newest result page with up to 1,000
        previously seen papers. Checks run only when requested and may miss
        older additions.
      </p>
      {error && <p role="alert">{error}</p>}
      {notice && <p role="status">{notice}</p>}
      {busy && <p role="status">Checking saved search…</p>}
      {!monitors.length && (
        <p>
          No saved searches. Run a Discover search and choose “Monitor this
          search”.
        </p>
      )}
      {monitors.map((m) => (
        <article className="dataset-card" key={m.id}>
          <h2>{m.query.text}</h2>
          <p>
            {m.query.providers.join(", ")} · Last checked:{" "}
            {m.checked_at ?? "Never"}
          </p>
          <p>
            Years {m.query.year_from ?? "any"}–{m.query.year_to ?? "any"};
            citations {m.query.min_citations ?? "any"}–
            {m.query.max_citations ?? "any"};{" "}
            {m.query.open_access ? "open access only" : "all access types"}.
          </p>
          <button disabled={busy} onClick={() => void refresh(m)}>
            Check now
          </button>
          <button disabled={busy} onClick={() => void remove(m.id)}>
            Delete saved search
          </button>
        </article>
      ))}
      {fresh.map((p) => (
        <article className="dataset-card" key={p.id}>
          <h3>{p.title}</h3>
          <p>
            {p.year ?? "Year unknown"} · {p.metric_source}
          </p>
          <button
            onClick={() => {
              void api
                .save(p)
                .then(() => setNotice("Saved publication to library."))
                .catch((e) => setError(String(e)));
            }}
          >
            Save paper
          </button>
        </article>
      ))}
    </section>
  );
}
