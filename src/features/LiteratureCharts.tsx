import { useRef, useState } from "react";
import { download } from "../services/export";
import { csv, type Collection, type Term } from "../services/literature";
function Figure({
  title,
  rows,
  children,
  canvasHeight = 440,
}: {
  title: string;
  rows: unknown[][];
  children: React.ReactNode;
  canvasHeight?: number;
}) {
  const ref = useRef<SVGSVGElement>(null);
  const [error, setError] = useState("");
  return (
    <figure className="literature-figure">
      <figcaption>{title}</figcaption>
      <svg
        ref={ref}
        viewBox={`0 0 800 ${canvasHeight}`}
        role="img"
        aria-label={title}
        xmlns="http://www.w3.org/2000/svg"
        style={{ color: "var(--text)" }}
      >
        <rect width="800" height={canvasHeight} fill="var(--panel, white)" />
        {children}
      </svg>
      <div className="toolbar">
        <button
          onClick={() =>
            void download("sciforatlas-figure.csv", csv(rows)).catch((e) =>
              setError(String(e)),
            )
          }
        >
          CSV
        </button>
        <button
          onClick={() => {
            if (!ref.current) return;
            const clone = ref.current.cloneNode(true) as SVGSVGElement;
            const style = getComputedStyle(ref.current);
            clone.style.color = style.color;
            clone
              .querySelector("rect")
              ?.setAttribute(
                "fill",
                getComputedStyle(document.documentElement)
                  .getPropertyValue("--bg")
                  .trim() || "white",
              );
            void download(
              "sciforatlas-figure.svg",
              new XMLSerializer().serializeToString(clone),
              "image/svg+xml",
            ).catch((e) => setError(String(e)));
          }}
        >
          SVG
        </button>
      </div>
      {error && <p role="alert">{error}</p>}
    </figure>
  );
}
function Bars({ title, rows }: { title: string; rows: [string, number][] }) {
  const max = Math.max(1, ...rows.map((r) => r[1]));
  const canvasHeight = Math.max(440, rows.length * 22 + 80);
  const height = (canvasHeight - 80) / Math.max(1, rows.length);
  return (
    <Figure
      title={title}
      canvasHeight={canvasHeight}
      rows={[["Label", "Value"], ...rows]}
    >
      {rows.map(([label, value], i) => (
        <g key={label}>
          <title>
            {label}: {value.toFixed(3)}
          </title>
          <text
            x="225"
            y={35 + i * height + height * 0.6}
            textAnchor="end"
            fill="currentColor"
            fontSize="12"
          >
            {label.slice(0, 30)}
          </text>
          <rect
            x="235"
            y={30 + i * height}
            height={height * 0.8}
            width={(value / max) * 480}
            fill="#298b83"
          />
          <text
            x={240 + (value / max) * 480}
            y={35 + i * height + height * 0.6}
            fill="currentColor"
            fontSize="11"
          >
            {Number(value.toFixed(2))}
          </text>
        </g>
      ))}
    </Figure>
  );
}
function Heatmap({
  title,
  labels,
  matrix,
  top,
  filter,
}: {
  title: string;
  labels: string[];
  matrix: number[][];
  top: number;
  filter: string;
}) {
  const indices = labels
    .map((name, i) => ({ name, i }))
    .filter(({ name }) => name.toLowerCase().includes(filter.toLowerCase()))
    .slice(0, Math.min(top, 30));
  const names = indices.map(({ name }) => name);
  const count = names.length;
  matrix = indices.map(({ i }) => indices.map(({ i: j }) => matrix[i][j]));
  const max = Math.max(
    1,
    ...matrix.slice(0, count).flatMap((row) => row.slice(0, count)),
  );
  const step = 300 / Math.max(1, count);
  return (
    <Figure
      title={title}
      rows={[
        ["Article / keyword", ...names],
        ...names.map((label, i) => [label, ...matrix[i].slice(0, count)]),
      ]}
    >
      {names.map((label, i) => (
        <g key={i}>
          <text
            x="215"
            y={35 + i * step + step * 0.7}
            textAnchor="end"
            fill="currentColor"
            fontSize="10"
          >
            {label.slice(0, 30)}
          </text>
          <text
            transform={`translate(${235 + i * step},345) rotate(45)`}
            fontSize="10"
            fill="currentColor"
          >
            {label.slice(0, 16)}
          </text>
          {names.map((other, j) => (
            <rect
              key={j}
              x={225 + j * step}
              y={30 + i * step}
              width={step - 1}
              height={step - 1}
              fill={`hsl(174 55% ${94 - (60 * (matrix[i]?.[j] ?? 0)) / max}%)`}
              tabIndex={0}
            >
              <title>
                {label} / {other}: {(matrix[i]?.[j] ?? 0).toFixed(3)}
              </title>
            </rect>
          ))}
        </g>
      ))}
    </Figure>
  );
}
export default function LiteratureCharts({
  data,
  top,
  filter,
  metric,
}: {
  data: Collection;
  top: number;
  filter: string;
  metric: "frequency" | "documents" | "per_1000" | "tf_idf";
}) {
  const rows = (terms: Term[]): [string, number][] =>
    terms
      .filter((t) => t.term.includes(filter.toLowerCase()))
      .sort((a, b) => b[metric] - a[metric])
      .slice(0, top)
      .map((t) => [t.term, t[metric]]);
  const box = data.word_count_box ?? [];
  const max = Math.max(1, box[4] ?? 0);
  const x = (v: number) => 80 + (v / max) * 620;
  const labels = [
    ...new Set([...data.methods, ...data.materials].map(([label]) => label)),
  ]
    .filter((s) => s.includes(filter.toLowerCase()))
    .slice(0, top);
  const methods = new Map(data.methods),
    materials = new Map(data.materials);
  const largest = Math.max(
    1,
    ...labels.map((s) => (methods.get(s) ?? 0) + (materials.get(s) ?? 0)),
  );
  const stackedHeight = Math.max(440, labels.length * 22 + 90);
  const height = (stackedHeight - 90) / Math.max(1, labels.length);
  return (
    <div className="literature-charts">
      <Bars title={`Terms — ${metric}`} rows={rows(data.terms)} />
      <Bars
        title={`Two- and three-word phrases — ${metric}`}
        rows={rows(data.phrases)}
      />
      <Bars
        title="Publications by year (explicit metadata only)"
        rows={Object.entries(data.years).map(([y, n]) => [y, n])}
      />
      <Heatmap
        title="Keyword co-occurrence (document counts)"
        labels={data.cooccurrence_labels}
        matrix={data.cooccurrence}
        top={top}
        filter={filter}
      />
      <Heatmap
        title="Article cosine similarity (TF-IDF)"
        labels={data.similarity_labels}
        matrix={data.similarity}
        top={top}
        filter={filter}
      />
      <Heatmap
        title="Article vocabulary overlap (Jaccard)"
        labels={data.similarity_labels}
        matrix={data.overlap}
        top={top}
        filter={filter}
      />
      <Figure
        title="Methods and materials — literal phrase document counts"
        canvasHeight={stackedHeight}
        rows={[
          ["Phrase", "Methods", "Materials"],
          ...labels.map((s) => [s, methods.get(s) ?? 0, materials.get(s) ?? 0]),
        ]}
      >
        {labels.map((s, i) => {
          const m = methods.get(s) ?? 0,
            n = materials.get(s) ?? 0;
          return (
            <g key={s}>
              <title>
                {s}: methods {m}, materials {n}; categories may overlap
              </title>
              <text
                x="225"
                y={35 + i * height + height * 0.6}
                textAnchor="end"
                fontSize="12"
                fill="currentColor"
              >
                {s.slice(0, 30)}
              </text>
              <rect
                x="235"
                y={30 + i * height}
                width={(m / largest) * 480}
                height={height * 0.8}
                fill="#298b83"
              />
              <rect
                x={235 + (m / largest) * 480}
                y={30 + i * height}
                width={(n / largest) * 480}
                height={height * 0.8}
                fill="#b77934"
              />
            </g>
          );
        })}
        <text x="235" y={stackedHeight - 20} fill="currentColor">
          Teal: methods · Ochre: materials (overlapping categories)
        </text>
      </Figure>
      <Figure
        title="Article word counts — min, Q1, median, Q3, max"
        rows={[["Min", "Q1", "Median", "Q3", "Max"], box]}
      >
        {box.length === 5 && (
          <g>
            <title>{box.join(", ")}</title>
            <line
              x1={x(box[0])}
              x2={x(box[4])}
              y1="180"
              y2="180"
              stroke="currentColor"
            />
            <rect
              x={x(box[1])}
              y="130"
              width={Math.max(1, x(box[3]) - x(box[1]))}
              height="100"
              fill="#298b83"
            />
            <line
              x1={x(box[2])}
              x2={x(box[2])}
              y1="120"
              y2="240"
              stroke="currentColor"
            />
            {box.map((v, i) => (
              <text
                key={i}
                x={x(v)}
                y={270 + (i % 2) * 25}
                fill="currentColor"
                textAnchor="middle"
              >
                {Number(v.toFixed(1))}
              </text>
            ))}
          </g>
        )}
      </Figure>
    </div>
  );
}
