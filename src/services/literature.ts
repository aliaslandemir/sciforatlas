import { invoke } from "@tauri-apps/api/core";
export interface Options {
  recursive: boolean;
  convert: boolean;
  include_references: boolean;
  stopwords: string[];
  sections: string[];
}
export interface Progress {
  running: boolean;
  total: number;
  completed: number;
  converted: number;
  cached: number;
  errors: string[];
  cancelled: boolean;
  elapsed_ms: number;
  conversion_ms: number;
  article_ms: number;
  collection_ms: number;
}
export interface Term {
  term: string;
  frequency: number;
  documents: number;
  per_1000: number;
  tf_idf: number;
}
export interface Summary {
  id: string;
  source: string;
  title: string | null;
  doi: string | null;
  year: number | null;
  words: number;
}
export interface Collection {
  warnings?: string[];
  incomplete: boolean;
  errors: string[];
  options: Options;
  articles: Summary[];
  duplicates: string[];
  years: Record<string, number>;
  terms: Term[];
  phrases: Term[];
  keywords: [string, number][];
  authors: [string, number][];
  cited_dois: [string, number][];
  methods: [string, number][];
  materials: [string, number][];
  cooccurrence_labels: string[];
  cooccurrence: number[][];
  similarity_labels: string[];
  similarity: number[][];
  overlap: number[][];
  word_count_box: number[];
}
export interface Passage {
  section: string;
  line: number;
  text: string;
}
export interface Statistics {
  words: number;
  unique_words: number;
  terms: Record<string, number>;
  bigrams: Record<string, number>;
  trigrams: Record<string, number>;
}
export interface Article extends Omit<Summary, "words"> {
  warnings?: string[];
  analyzed_at: string;
  authors: string[];
  author_keywords: string[];
  candidate_keywords: [string, number][];
  cited_dois: string[];
  fields: Record<string, Passage[]>;
  sections: Passage[];
  statistics: Statistics;
  section_statistics: Record<string, Statistics>;
}
export const literature = {
  folder: (output: boolean) =>
    invoke<string | null>("literature_folder", { output }),
  run: (options: Options) => invoke<Collection>("literature_run", { options }),
  progress: () => invoke<Progress>("literature_progress"),
  cancel: () => invoke<void>("literature_cancel"),
  result: () => invoke<Collection | null>("literature_result", { id: null }),
  article: (id: string) => invoke<Article | null>("literature_result", { id }),
};
export function csv(rows: unknown[][]): string {
  return rows
    .map((row) =>
      row
        .map((value) => {
          let text =
            value == null
              ? ""
              : typeof value === "object"
                ? JSON.stringify(value)
                : String(value);
          if (/^[=+@\-\t\r]/.test(text)) text = "'" + text;
          return '"' + text.replaceAll('"', '""') + '"';
        })
        .join(","),
    )
    .join("\r\n");
}
export function articleCsv(article: Article): string {
  return csv([
    ["Field", "Value", "Section", "Source line", "Source"],
    ...[
      ["title", article.title],
      ["doi", article.doi],
      ["authors", article.authors],
      ["year", article.year],
      ["author_keywords", article.author_keywords],
      ["candidate_keywords", article.candidate_keywords],
      ["cited_dois", article.cited_dois],
      ["statistics", article.statistics],
      ["section_statistics", article.section_statistics],
    ].map(([field, value]) => [field, value, "", "", article.source]),
    ...Object.entries(article.fields).flatMap(([field, passages]) =>
      passages.map((p) => [field, p.text, p.section, p.line, article.source]),
    ),
  ]);
}
