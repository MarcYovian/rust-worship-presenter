export const DEFAULT_SERVER_PORT = 38450;

export interface LocationLike {
  protocol: string;
  hostname: string;
  host: string;
  port: string;
  origin: string;
}

export function isTauriRuntime(win: unknown = typeof window !== "undefined" ? window : undefined): boolean {
  if (!win || typeof win !== "object") return false;
  return "__TAURI_INTERNALS__" in win || "__TAURI__" in win;
}

export function resolveServerOrigin(
  serverPort = DEFAULT_SERVER_PORT,
  loc: LocationLike | undefined = typeof window !== "undefined" ? window.location : undefined,
  inTauri: boolean = isTauriRuntime()
): string {
  if (inTauri) {
    return `http://127.0.0.1:${serverPort}`;
  }
  if (!loc) {
    return `http://127.0.0.1:${serverPort}`;
  }
  const protocol = loc.protocol.toLowerCase();
  const hostname = loc.hostname.toLowerCase();
  const isTauriProtocol =
    protocol === "tauri:" ||
    hostname === "tauri.localhost" ||
    protocol === "file:";
  const isViteDev =
    loc.port === "1420" && (hostname === "127.0.0.1" || hostname === "localhost");

  if (isTauriProtocol || isViteDev || !loc.origin || loc.origin === "null") {
    return `http://127.0.0.1:${serverPort}`;
  }
  return loc.origin;
}

export function resolveWsUrl(
  path: string,
  serverPort = DEFAULT_SERVER_PORT,
  loc: LocationLike | undefined = typeof window !== "undefined" ? window.location : undefined,
  inTauri: boolean = isTauriRuntime()
): string {
  const origin = resolveServerOrigin(serverPort, loc, inTauri);
  const wsOrigin = origin.replace(/^https:/i, "wss:").replace(/^http:/i, "ws:");
  const normalizedPath = path.startsWith("/") ? path : `/${path}`;
  return `${wsOrigin}${normalizedPath}`;
}

export function resolveMediaUrl(
  filename: string | null | undefined,
  serverPort = DEFAULT_SERVER_PORT,
  loc: LocationLike | undefined = typeof window !== "undefined" ? window.location : undefined,
  inTauri: boolean = isTauriRuntime()
): string | null {
  if (!filename) return null;
  const trimmed = filename.trim();
  if (!trimmed) return null;
  if (/^(https?:|data:|blob:)/i.test(trimmed)) {
    return trimmed;
  }
  const cleanName = trimmed.replace(/^\/?media\//i, "");
  if (!cleanName || cleanName.includes("..") || cleanName.includes("/") || cleanName.includes("\\")) {
    return null;
  }
  const origin = resolveServerOrigin(serverPort, loc, inTauri);
  return `${origin}/media/${encodeURIComponent(cleanName)}`;
}

export function isVideoFilename(filename: string | null | undefined): boolean {
  if (!filename) return false;
  return /\.(mp4|webm)$/i.test(filename.trim());
}
