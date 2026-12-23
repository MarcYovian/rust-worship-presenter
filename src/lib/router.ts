import { isTauriRuntime } from "./runtime";

export type RouteView = "operator" | "projector" | "obs" | "stage" | "remote";

interface TauriInternalsLike {
  metadata?: {
    currentWindow?: {
      label?: string;
    };
  };
}

export function resolveRouteFromPath(pathname: string): RouteView {
  const normalized = pathname.trim().toLowerCase();
  if (normalized === "/projector" || normalized.startsWith("/projector/")) {
    return "projector";
  }
  if (normalized === "/obs" || normalized.startsWith("/obs/")) {
    return "obs";
  }
  if (normalized === "/stage" || normalized.startsWith("/stage/")) {
    return "stage";
  }
  if (normalized === "/remote" || normalized.startsWith("/remote/")) {
    return "remote";
  }
  return "operator";
}

export function resolveRoute(pathname: string, windowLabel?: string | null): RouteView {
  const label = windowLabel?.trim().toLowerCase();
  if (label === "projector") return "projector";
  if (label === "obs") return "obs";
  if (label === "stage") return "stage";
  if (label === "remote") return "remote";
  return resolveRouteFromPath(pathname);
}

export function getSyncTauriWindowLabel(
  win: unknown = typeof window !== "undefined" ? window : undefined
): string | null {
  if (!isTauriRuntime(win)) return null;
  const internals = (win as { __TAURI_INTERNALS__?: TauriInternalsLike }).__TAURI_INTERNALS__;
  const label = internals?.metadata?.currentWindow?.label;
  return typeof label === "string" && label.trim().length > 0 ? label : null;
}

export async function detectTauriWindowLabel(): Promise<string | null> {
  const syncLabel = getSyncTauriWindowLabel();
  if (syncLabel) return syncLabel;
  if (!isTauriRuntime()) return null;
  try {
    const { getCurrentWindow } = await import("@tauri-apps/api/window");
    return getCurrentWindow().label ?? null;
  } catch {
    return null;
  }
}

export function resolveCurrentBrowserRoute(
  win: Pick<Window, "location"> | undefined = typeof window !== "undefined" ? window : undefined
): RouteView {
  const pathname = win?.location?.pathname ?? "/";
  const label = getSyncTauriWindowLabel(win);
  return resolveRoute(pathname, label);
}

/**
 * Applies `obs-transparent` on `<html>` synchronously BEFORE mounting Svelte
 * so OBS Browser Source has zero dark flash on initial load.
 */
export function applyRouteDocumentClasses(
  route: RouteView,
  doc: Pick<Document, "documentElement"> | undefined = typeof document !== "undefined" ? document : undefined
): void {
  if (!doc?.documentElement) return;
  if (route === "obs") {
    doc.documentElement.classList.add("obs-transparent");
  } else {
    doc.documentElement.classList.remove("obs-transparent");
  }
}
