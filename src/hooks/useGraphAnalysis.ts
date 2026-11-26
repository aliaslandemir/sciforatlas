import { useEffect, useState } from "react";
import type { CitationGraph } from "../types";
import { analyzeGraph, type Intelligence } from "../services/intelligence";
export function useGraphAnalysis(graph: CitationGraph | null) {
  const [result, setResult] = useState<{
    graph: CitationGraph;
    analysis: Intelligence;
  } | null>(null);
  useEffect(() => {
    if (!graph) return;
    let active = true;
    const fallback = () => {
      void Promise.resolve().then(() => {
        if (active) setResult({ graph, analysis: analyzeGraph(graph) });
      });
    };
    if (typeof Worker === "undefined") {
      fallback();
      return () => {
        active = false;
      };
    }
    let worker: Worker;
    try {
      worker = new Worker(
        new URL("../services/intelligence.worker.ts", import.meta.url),
        { type: "module" },
      );
    } catch {
      console.warn(
        "Local analysis worker unavailable; using bounded in-thread analysis.",
      );
      fallback();
      return () => {
        active = false;
      };
    }
    worker.onmessage = (event: MessageEvent<Intelligence>) => {
      if (active) setResult({ graph, analysis: event.data });
    };
    worker.onerror = () => {
      console.warn(
        "Local analysis worker failed; using bounded in-thread analysis.",
      );
      worker.terminate();
      fallback();
    };
    worker.postMessage(graph);
    return () => {
      active = false;
      worker.terminate();
    };
  }, [graph]);
  return result?.graph === graph ? result.analysis : null;
}
