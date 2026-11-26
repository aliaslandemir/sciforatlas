import { invoke, isTauri } from "@tauri-apps/api/core";
import type {
  Publication,
  SearchQuery,
  SearchResult,
  CitationGraph,
  DatasetResult,
  Monitor,
  TimelineResult,
} from "../types";
export const desktopAvailable = () => isTauri();
function call<T>(command: string, args?: Record<string, unknown>): Promise<T> {
  if (!desktopAvailable())
    return Promise.reject(
      new Error(
        "Open the desktop app to search databases and use your saved library.",
      ),
    );
  return invoke<T>(command, args);
}
export const api = {
  credentialStatus: () =>
    call<{ provider: string; active: boolean }[]>("credential_status"),
  configureCredential: (provider: string, action: string, secret?: string) =>
    call<void>("configure_credential", {
      provider,
      action,
      secret: secret ?? null,
    }),
  timeline: (year: number | null, page: number) =>
    call<TimelineResult>("library_timeline", { year, page }),
  graph: (
    id: string,
    options: import("../types").CitationOptions,
    sessionId: string | null,
    requestId: string,
  ) =>
    call<CitationGraph>("explore_citations", {
      id,
      options,
      sessionId,
      requestId,
    }),
  datasets: (text: string, provider: string, page: number) =>
    call<DatasetResult>("search_datasets", { text, provider, page }),
  monitors: () => call<Monitor[]>("list_monitors"),
  saveMonitor: (monitor: Monitor) => call<void>("save_monitor", { monitor }),
  removeMonitor: (id: string) => call<void>("remove_monitor", { id }),
  search: (query: SearchQuery, requestId: string) =>
    call<SearchResult>("search_publications", { query, requestId }),
  cancel: (requestId: string) => call<void>("cancel_search", { requestId }),
  save: (publication: Publication) =>
    call<string>("save_publication", { publication }),
  library: (text: string, page: number) =>
    call<SearchResult>("list_library", { text, page }),
  remove: (id: string) => call<void>("remove_publication", { id }),
};
export function safeUrl(value: string | null): string | undefined {
  if (!value) return;
  try {
    const url = new URL(value);
    return url.protocol === "https:" ? url.href : undefined;
  } catch {
    return;
  }
}
