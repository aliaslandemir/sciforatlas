export interface Publication {
  research_metrics?: {
    fwci: number | null;
    citation_percentile: number | null;
    topic_id: string | null;
    topic_name: string | null;
    subfield: string | null;
    source: string;
    retrieved_at: string;
  } | null;
  provenance?: {
    provider: string;
    provider_id: string;
    retrieved_at: string;
    fields: Record<string, unknown>;
  }[];
  id: string;
  provider_id: string;
  doi: string | null;
  title: string;
  authors: string[];
  year: number | null;
  publication_date?: string | null;
  journal: string | null;
  citations: number | null;
  abstract_text: string | null;
  is_oa: boolean | null;
  landing_url: string | null;
  pdf_url: string | null;
  publication_type: string | null;
  metric_source: string;
  retrieved_at: string;
}
export interface SearchQuery {
  refresh?: boolean;
  snapshot_id?: string | null;
  providers: string[];
  text: string;
  page: number;
  per_page: number;
  year_from: number | null;
  year_to: number | null;
  min_citations: number | null;
  max_citations: number | null;
  open_access: boolean;
  sort: "relevance" | "citations" | "date";
}
export interface SearchResult {
  snapshot_id?: string | null;
  count_kind?: "exact" | "estimated" | "incomplete";
  provider_total?: number | null;
  statuses?: ProviderStatus[];
  publications: Publication[];
  total: number;
  page: number;
  per_page: number;
  cached: boolean;
}
export const initialQuery: SearchQuery = {
  providers: ["OpenAlex"],
  text: "",
  page: 1,
  per_page: 25,
  year_from: null,
  year_to: null,
  min_citations: null,
  max_citations: null,
  open_access: false,
  sort: "relevance",
};
export interface ProviderStatus {
  total?: number | null;
  provider: string;
  error: string | null;
}
export interface CitationOptions {
  direction: string;
  depth: number;
  max_nodes: number;
  max_edges: number;
  request_budget: number;
}
export interface CitationGraph {
  session_id?: string;
  seed_id?: string;
  progress?: Record<string, { offset: number; done: boolean }>;
  warnings?: string[];
  requests_used?: number;
  cache_hits?: number;
  publications: Publication[];
  edges: { source: string; target: string }[];
  truncated: boolean;
}
export interface Dataset {
  id: string;
  title: string;
  description: string | null;
  authors: string[];
  year: number | null;
  repository: string | null;
  doi: string | null;
  url: string | null;
  license: string | null;
  formats: string[];
  sizes: string[];
  related_identifiers: string[];
  source: string;
  retrieved_at: string;
}
export interface DatasetResult {
  datasets: Dataset[];
  total: number;
  page: number;
}
export interface Monitor {
  id: string;
  query: SearchQuery;
  seen: string[];
  checked_at: string | null;
}

export interface TimelineResult {
  years: { year: number | null; count: number }[];
  publications: Publication[];
  total: number;
  page: number;
}
