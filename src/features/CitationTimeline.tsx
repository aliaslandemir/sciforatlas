import type { Intelligence } from "../services/intelligence";
import { ResearchMetrics } from "./CitationInsights";
import type { CitationGraph, Publication } from "../types";
import { chronologicalPapers, wordOverlap } from "../services/similarity";

function Overlap({
  label,
  reference,
  candidate,
}: {
  label: string;
  reference: string | null;
  candidate: string | null;
}) {
  const score = wordOverlap(reference, candidate);
  return (
    <div className="word-overlap">
      <strong>
        {label}: {score ? `${Math.round(score.percent)}%` : "Unavailable"}
      </strong>
      {score ? (
        <>
          <meter
            aria-label={`${label} word overlap`}
            min={0}
            max={100}
            value={score.percent}
          />
          <span>
            {score.shared.length} shared / {score.union} unique words across
            both texts
          </span>
          <details>
            <summary>Shared words ({score.shared.length})</summary>
            <p>{score.shared.join(", ") || "No shared words."}</p>
          </details>
        </>
      ) : (
        <span>Missing text or no comparable words.</span>
      )}
    </div>
  );
}
export default function CitationTimeline({
  graph,
  selected,
  onSelect,
  analysis,
  visibleIds,
}: {
  graph: CitationGraph;
  analysis?: Intelligence | null;
  visibleIds?: Set<string>;
  selected: Publication | null;
  onSelect: (paper: Publication) => void;
}) {
  const assessed =
    graph.publications.find((p) => p.id === graph.seed_id) ??
    graph.publications[0];
  if (!assessed) return <p>No publications returned.</p>;
  return (
    <section aria-label="Citation timeline">
      <div className="citation-anchor">
        <span>Assessed paper</span>
        <h2>{assessed.title}</h2>
        <p>
          All text comparisons use this assessed paper. Incremental expansion
          keeps this anchor; Explore starts a new assessment.
        </p>
      </div>
      <details className="similarity-method">
        <summary>How word similarity is calculated</summary>
        <p>
          Title is compared with title; abstract with abstract. Percentages are
          shared unique words divided by all unique words across the two texts
          (Jaccard overlap). Case and punctuation are ignored, repeated words
          count once, and common English function words are excluded. This
          measures wording overlap, not scientific agreement or semantic
          relevance. Calculated locally; no AI upload.
        </p>
        <p>
          Oldest papers appear first; unknown dates appear last. Year-only dates
          are labeled. Spacing is by paper, not elapsed time. Citation
          relationships come from the provider, not the similarity score.
        </p>
      </details>
      <ol className="citation-timeline">
        {chronologicalPapers(graph.publications)
          .filter((p) => !visibleIds || visibleIds.has(p.id))
          .map((paper) => {
            const isAnchor = paper.id === assessed.id;
            const references = graph.edges.some(
              (edge) => edge.source === assessed.id && edge.target === paper.id,
            );
            const cites = graph.edges.some(
              (edge) => edge.source === paper.id && edge.target === assessed.id,
            );
            return (
              <li key={paper.id} className={isAnchor ? "assessed-paper" : ""}>
                <div className="citation-date">
                  {paper.publication_date ? (
                    <time dateTime={paper.publication_date}>
                      {paper.publication_date}
                    </time>
                  ) : paper.year !== null ? (
                    `${paper.year} (year only)`
                  ) : (
                    "Date unknown"
                  )}
                </div>
                <article className="citation-card" aria-label={paper.title}>
                  <span className="citation-relationship">
                    {isAnchor
                      ? "Assessed paper"
                      : [
                          references && "Cited by assessed paper",
                          cites && "Cites assessed paper",
                        ]
                          .filter(Boolean)
                          .join(" · ") ||
                        (analysis?.distances.has(paper.id)
                          ? `Indirect connection (${analysis.distances.get(paper.id)} citation hops)`
                          : "No direct citation recorded")}
                  </span>
                  <h3>
                    <button
                      aria-pressed={selected?.id === paper.id}
                      onClick={() => onSelect(paper)}
                    >
                      {paper.title}
                    </button>
                  </h3>
                  <dl className="citation-metadata">
                    <div>
                      <dt>Journal / venue</dt>
                      <dd>{paper.journal ?? "Unknown"}</dd>
                    </div>
                    <div>
                      <dt>Citations</dt>
                      <dd>{paper.citations?.toLocaleString() ?? "Unknown"}</dd>
                    </div>
                  </dl>
                  <p>
                    Community {analysis?.communities.get(paper.id) ?? "…"} ·
                    Text topic {analysis?.topics.get(paper.id) || "Unavailable"}{" "}
                    · Provider topic:{" "}
                    {paper.research_metrics?.topic_name ?? "Unavailable"}
                  </p>
                  <ResearchMetrics paper={paper} />
                  {!isAnchor && (
                    <p>
                      TF-IDF cosine similarity to assessed paper:{" "}
                      {analysis?.similarity.get(paper.id) != null
                        ? `${(analysis.similarity.get(paper.id)! * 100).toFixed(1)}%`
                        : "Unavailable"}{" "}
                      ·{" "}
                      {paper.abstract_text
                        ? "Title + abstract"
                        : "Title only (abstract unavailable)"}
                    </p>
                  )}
                  {!isAnchor && (
                    <div className="citation-similarity">
                      <Overlap
                        label="Title overlap"
                        reference={assessed.title}
                        candidate={paper.title}
                      />
                      <Overlap
                        label="Abstract overlap"
                        reference={assessed.abstract_text}
                        candidate={paper.abstract_text}
                      />
                    </div>
                  )}
                  <small>
                    Source: {paper.metric_source} · Retrieved:{" "}
                    {paper.retrieved_at}
                  </small>
                </article>
              </li>
            );
          })}
      </ol>
    </section>
  );
}
