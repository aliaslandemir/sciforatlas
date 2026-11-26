import type { Publication } from "../types";
import { safeUrl } from "../services/api";
export default function PublicationDetail({
  publication: p,
  close,
  save,
  busy,
}: {
  publication: Publication;
  close: () => void;
  save: () => void;
  busy: boolean;
}) {
  const link = safeUrl(p.doi ? `https://doi.org/${p.doi}` : p.landing_url);
  return (
    <aside className="detail" aria-label="Publication details">
      <div className="section-heading">
        <span className="eyebrow">PUBLICATION DETAILS</span>
        <button onClick={close} aria-label="Close details">
          ×
        </button>
      </div>
      <h2>{p.title}</h2>
      <p>{p.authors.join(", ") || "Authors unavailable"}</p>
      <dl>
        <dt>Published</dt>
        <dd>{p.publication_date ?? p.year ?? "Unknown"}</dd>
        <dt>Journal</dt>
        <dd>{p.journal ?? "Unknown"}</dd>
        <dt>Citations</dt>
        <dd>{p.citations?.toLocaleString() ?? "Unknown"}</dd>
        <dt>Access</dt>
        <dd>
          {p.is_oa === null
            ? "Unknown"
            : p.is_oa
              ? "Open access"
              : "Not listed as open access"}
        </dd>
        <dt>Type</dt>
        <dd>{p.publication_type ?? "Unknown"}</dd>
        <dt>DOI</dt>
        <dd>{p.doi ?? "Unavailable"}</dd>
      </dl>
      <h3>Abstract</h3>
      <p className="abstract">
        {p.abstract_text ??
          "No abstract is available from the retrieved providers."}
      </p>
      <p className="muted">
        {p.provenance?.length
          ? "Citation count source"
          : "Metadata and citation count"}
        : {p.metric_source}. Retrieved{" "}
        {new Date(p.retrieved_at).toLocaleString()}.
      </p>
      {!!p.provenance?.length && (
        <details>
          <summary>
            Provider metadata and conflicts ({p.provenance.length} sources)
          </summary>
          <p>
            Missing metadata is filled in provider order: OpenAlex, Crossref,
            Europe PMC. Conflicting values are retained below. Citation counts
            are never added together.
          </p>
          {p.provenance.map((source) => (
            <section key={source.provider + source.provider_id}>
              <h4>{source.provider}</h4>
              <p>
                {source.provider_id} · Retrieved {source.retrieved_at}
              </p>
              <dl>
                {Object.entries(source.fields)
                  .filter(
                    ([key]) =>
                      ![
                        "id",
                        "provider_id",
                        "metric_source",
                        "retrieved_at",
                      ].includes(key),
                  )
                  .map(([key, value]) => (
                    <div key={key}>
                      <dt>{key.replaceAll("_", " ")}</dt>
                      <dd>
                        {value == null
                          ? "Unknown"
                          : Array.isArray(value)
                            ? value.join(", ")
                            : String(value)}
                      </dd>
                    </div>
                  ))}
              </dl>
            </section>
          ))}
        </details>
      )}
      <button className="primary" disabled={busy} onClick={save}>
        Save to library
      </button>
      {link && (
        <p>
          <a href={link} target="_blank" rel="noreferrer">
            Publication source ↗
          </a>
        </p>
      )}
      <p className="muted">
        PDF import and download will be added in the document-management phase.
      </p>
    </aside>
  );
}
