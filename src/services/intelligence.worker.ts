import { analyzeGraph } from "./intelligence";
import type { CitationGraph } from "../types";
self.onmessage = (event: MessageEvent<CitationGraph>) => {
  self.postMessage(analyzeGraph(event.data));
};
