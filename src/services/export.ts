import { invoke, isTauri } from "@tauri-apps/api/core";
import type { Publication } from "../types";
export type ExportFormat = "bib" | "ris" | "csv" | "json";
const tex = (s: string) =>
  s
    .replace(
      /[\\{}%&#_$~^]/g,
      (c) =>
        ({
          "\\": "\\textbackslash{}",
          "~": "\\textasciitilde{}",
          "^": "\\textasciicircum{}",
        })[c] ?? `\\${c}`,
    )
    .replace(/[\r\n]+/g, " ");
const line = (s: string) => s.replace(/[\r\n]+/g, " ");
export function exportPublications(
  papers: Publication[],
  format: ExportFormat,
): string {
  if (format === "json") return JSON.stringify(papers, null, 2);
  if (format === "bib")
    return papers
      .map((p, i) => {
        const fields: [string, string | null][] = [
          ["title", p.title],
          [
            "author",
            p.authors.length
              ? p.authors.map((a) => tex(a)).join(" and ")
              : null,
          ],
          ["year", p.year?.toString() ?? null],
          ["journal", p.journal],
          ["doi", p.doi],
          ["url", p.landing_url],
        ];
        return `@${p.journal ? "article" : "misc"}{sciforatlas${i + 1},\n${fields
          .filter(([, v]) => v !== null)
          .map(([k, v]) => `  ${k} = {${k === "author" ? v : tex(v!)}},`)
          .join("\n")}\n}`;
      })
      .join("\n\n");
  if (format === "ris")
    return papers
      .map((p) =>
        [
          `TY  - ${p.journal ? "JOUR" : "GEN"}`,
          `TI  - ${line(p.title)}`,
          ...p.authors.map((a) => `AU  - ${line(a)}`),
          ...(p.year ? [`PY  - ${p.year}`] : []),
          ...(p.journal ? [`JO  - ${line(p.journal)}`] : []),
          ...(p.doi ? [`DO  - ${line(p.doi)}`] : []),
          "ER  -",
        ].join("\n"),
      )
      .join("\n\n");
  const cell = (v: unknown) => {
    let s = v == null ? "" : String(v);
    if (/^[=+@\-\t\r]/.test(s)) s = `'${s}`;
    return `"${s.replaceAll('"', '""')}"`;
  };
  return [
    [
      "Title",
      "Authors",
      "Year",
      "Journal",
      "DOI",
      "Citations",
      "Source",
      "Retrieved",
    ],
    ...papers.map((p) => [
      p.title,
      p.authors.join("; "),
      p.year,
      p.journal,
      p.doi,
      p.citations,
      p.metric_source,
      p.retrieved_at,
    ]),
  ]
    .map((row) => row.map(cell).join(","))
    .join("\r\n");
}
export async function download(
  name: string,
  content: string,
  type = "text/plain;charset=utf-8",
) {
  if (isTauri()) return invoke<boolean>("export_file", { name, content });
  const url = URL.createObjectURL(new Blob([content], { type }));
  const a = document.createElement("a");
  a.href = url;
  a.download = name;
  document.body.append(a);
  a.click();
  a.remove();
  setTimeout(() => URL.revokeObjectURL(url), 1000);
  return true;
}

export function graphML(graph: import("../types").CitationGraph): string {
  const xml = (s: string) =>
    s.replace(
      /[&<>"']/g,
      (c) =>
        ({
          "&": "&amp;",
          "<": "&lt;",
          ">": "&gt;",
          '"': "&quot;",
          "'": "&apos;",
        })[c]!,
    );
  return `<?xml version="1.0" encoding="UTF-8"?>\n<graphml xmlns="http://graphml.graphdrawing.org/xmlns"><key id="title" for="node" attr.name="title" attr.type="string"/><graph edgedefault="directed">${graph.publications.map((p) => `<node id="${xml(p.id)}"><data key="title">${xml(p.title)}</data></node>`).join("")}${graph.edges.map((e, i) => `<edge id="e${i}" source="${xml(e.source)}" target="${xml(e.target)}"/>`).join("")}</graph></graphml>`;
}
