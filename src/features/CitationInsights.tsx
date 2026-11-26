import type { Publication } from "../types";
import type { Intelligence } from "../services/intelligence";
export function ResearchMetrics({ paper }: { paper: Publication }) {
  const m = paper.research_metrics;
  return (
    <div className="research-metrics">
      <strong>Field-normalized impact</strong>
      <p>
        FWCI: {m?.fwci?.toFixed(2) ?? "Unavailable"} · Citation percentile:{" "}
        {m?.citation_percentile != null
          ? `${(m.citation_percentile * 100).toFixed(1)}th`
          : "Unavailable"}
      </p>
      {m && (
        <small>
          {m.source} · {m.subfield ?? "Subfield unavailable"} · Retrieved{" "}
          {m.retrieved_at}
        </small>
      )}
      <details>
        <summary>Metric interpretation</summary>
        <p>
          OpenAlex compares citations with works of the same type, publication
          year and primary subfield, using the publication year plus three
          following years. FWCI 1 means expected impact; percentiles express
          relative standing. Recent windows are incomplete. Missing metrics stay
          unavailable. These provider metrics are separate from local network
          PageRank.
        </p>
      </details>
    </div>
  );
}
export default function CitationInsights({
  analysis,
  onSelect,
}: {
  analysis: Intelligence | null;
  onSelect: (paper: Publication) => void;
}) {
  if (!analysis)
    return <p role="status">Calculating local network and text analysis…</p>;
  return (
    <details className="citation-insights" open>
      <summary>Scientific development and research groups</summary>
      <h3>Foundational candidates in this network</h3>
      <p>
        Candidates precede or share the assessed paper’s year and are cited by
        later-year papers here. Score = neighborhood PageRank × (1 + number of
        later-year citing papers). This heuristic is sensitive to missing edges
        and retrieval budgets, and does not establish historical priority.
      </p>
      {analysis.foundations.length ? (
        <ol>
          {analysis.foundations.map((item) => (
            <li key={item.paper.id}>
              <button onClick={() => onSelect(item.paper)}>
                {item.paper.title}
              </button>{" "}
              · {item.paper.year} · {item.laterCitations} later-year citing
              papers · score {item.score.toFixed(4)}
            </li>
          ))}
        </ol>
      ) : (
        <p>
          No candidates have sufficient dated citation evidence in this subset.
        </p>
      )}
      <div className="citation-similarity">
        <div>
          <h3>Citation communities</h3>
          <p>
            Greedy modularity optimization on undirected citation links; groups
            can change as the network expands.
          </p>
          <ul>
            {analysis.communityGroups.map((group) => (
              <li key={group.id}>
                Community {group.id}: {group.members.length} papers ·{" "}
                {group.label}
              </li>
            ))}
          </ul>
        </div>
        <div>
          <h3>Text topic clusters</h3>
          <p>
            Local spherical k-means over TF-IDF vectors. Labels are
            highest-weight words, not curated scientific classifications.
          </p>
          <ul>
            {analysis.topicGroups.map((group) => (
              <li key={group.id}>
                {group.id ? `Topic cluster ${group.id}` : "Text unavailable"}:{" "}
                {group.members.length} papers · {group.label}
              </li>
            ))}
          </ul>
        </div>
      </div>
      <details>
        <summary>Text similarity method</summary>
        <p>
          TF-IDF uses titles (double weight) and available abstracts, log term
          frequency, smoothed inverse document frequency and cosine similarity.
          It measures weighted textual relatedness, not synonyms, entailment or
          scientific agreement. Missing abstracts use title-only evidence.
          Corpus limits: 1,500 tokens per paper, 4,000 terms; at most 8 clusters
          and 8 iterations.
        </p>
      </details>
    </details>
  );
}
