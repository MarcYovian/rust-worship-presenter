import type { RemoteCommand, ServerEvent } from "./types";

export type ConnectionStatus = "connecting" | "connected" | "reconnecting" | "disconnected";

export const WS_CLOSE_AUTH_REVOKED = 4001;

export interface WebSocketLike {
  readonly readyState: number;
  onopen: ((event: unknown) => void) | null;
  onmessage: ((event: { data: unknown }) => void) | null;
  onclose: ((event: { code?: number; reason?: string }) => void) | null;
  onerror: ((event: unknown) => void) | null;
  send(data: string): void;
  close(code?: number, reason?: string): void;
}

export type WebSocketFactory = (url: string) => WebSocketLike;

export interface WsClientOptions {
  url: string;
  onEvent: (event: ServerEvent) => void;
  onStatusChange?: (status: ConnectionStatus) => void;
  onAuthRevoked?: (reason: string) => void;
  initialBackoffMs?: number;
  maxBackoffMs?: number;
  webSocketFactory?: WebSocketFactory;
}

const WS_CONNECTING = 0;
const WS_OPEN = 1;

/**
 * Auto-reconnecting WebSocket client (NFR-005).
 * Uses exponential backoff (300ms -> 5000ms) so OBS, Stage, and Mobile Remote
 * automatically recover and resync state after brief Wi-Fi drops.
 * Stops reconnecting immediately on auth revocation close code 4001.
 */
export class WorshipWsClient {
  private ws: WebSocketLike | null = null;
  private readonly initialBackoffMs: number;
  private retryDelayMs: number;
  private readonly maxBackoffMs: number;
  private closedManually = false;
  private authRevoked = false;
  private reconnectTimer: ReturnType<typeof setTimeout> | null = null;

  constructor(private readonly options: WsClientOptions) {
    this.initialBackoffMs = Math.max(50, options.initialBackoffMs ?? 300);
    this.retryDelayMs = this.initialBackoffMs;
    this.maxBackoffMs = Math.max(this.initialBackoffMs, options.maxBackoffMs ?? 5000);
  }

  connect(): void {
    // Guard duplicate connect() calls while a socket is already connecting or open.
    if (
      !this.closedManually &&
      this.ws &&
      (this.ws.readyState === WS_CONNECTING || this.ws.readyState === WS_OPEN)
    ) {
      return;
    }

    this.closedManually = false;
    this.authRevoked = false;
    this.clearReconnectTimer();
    this.retryDelayMs = this.initialBackoffMs;
    this.options.onStatusChange?.("connecting");
    this.openSocket();
  }

  private createSocket(url: string): WebSocketLike {
    if (this.options.webSocketFactory) {
      return this.options.webSocketFactory(url);
    }
    return new WebSocket(url) as unknown as WebSocketLike;
  }

  private openSocket(): void {
    if (this.closedManually || this.authRevoked) return;

    // Detach any stale socket instance cleanly before opening a replacement.
    if (this.ws) {
      this.detachSocket(this.ws);
      this.ws = null;
    }

    let socket: WebSocketLike;
    try {
      socket = this.createSocket(this.options.url);
    } catch {
      this.options.onStatusChange?.("reconnecting");
      this.scheduleReconnect();
      return;
    }

    this.ws = socket;
    let closeHandled = false;

    const handleClosed = (code?: number, reason?: string) => {
      if (closeHandled || this.ws !== socket) return;
      closeHandled = true;
      this.detachSocket(socket);
      this.ws = null;

      if (this.closedManually) {
        this.options.onStatusChange?.("disconnected");
        return;
      }

      if (code === WS_CLOSE_AUTH_REVOKED) {
        this.authRevoked = true;
        this.clearReconnectTimer();
        this.options.onStatusChange?.("disconnected");
        this.options.onAuthRevoked?.(
          reason && reason.trim().length > 0
            ? reason
            : "Sesi remote dicabut karena PIN diperbarui oleh operator."
        );
        return;
      }

      this.options.onStatusChange?.("reconnecting");
      this.scheduleReconnect();
    };

    socket.onopen = () => {
      if (this.ws !== socket || this.closedManually) return;
      this.retryDelayMs = this.initialBackoffMs;
      this.clearReconnectTimer();
      this.options.onStatusChange?.("connected");
    };

    socket.onmessage = (msg) => {
      if (this.ws !== socket || this.closedManually) return;
      if (typeof msg.data !== "string") return;
      try {
        const parsed = JSON.parse(msg.data) as ServerEvent;
        if (parsed && typeof parsed === "object" && "type" in parsed) {
          this.options.onEvent(parsed);
        }
      } catch (err) {
        console.error("[WorshipWsClient] Invalid JSON event:", err);
      }
    };

    socket.onclose = (event) => {
      handleClosed(event?.code, event?.reason);
    };

    socket.onerror = () => {
      if (this.ws !== socket || closeHandled) return;
      // Close triggers onclose in browsers; guard closeHandled ensures no double reconnect.
      try {
        socket.close();
      } catch {
        handleClosed();
      }
    };
  }

  private detachSocket(socket: WebSocketLike): void {
    socket.onopen = null;
    socket.onmessage = null;
    socket.onclose = null;
    socket.onerror = null;
  }

  private clearReconnectTimer(): void {
    if (this.reconnectTimer !== null) {
      clearTimeout(this.reconnectTimer);
      this.reconnectTimer = null;
    }
  }

  private scheduleReconnect(): void {
    if (this.closedManually || this.authRevoked) return;
    if (this.reconnectTimer !== null) return;

    const delay = this.retryDelayMs;
    this.retryDelayMs = Math.min(this.retryDelayMs * 2, this.maxBackoffMs);
    this.reconnectTimer = setTimeout(() => {
      this.reconnectTimer = null;
      this.openSocket();
    }, delay);
  }

  sendCommand(command: RemoteCommand): boolean {
    if (!this.ws || this.ws.readyState !== WS_OPEN) {
      return false;
    }
    this.ws.send(JSON.stringify(command));
    return true;
  }

  disconnect(): void {
    this.closedManually = true;
    this.clearReconnectTimer();
    if (this.ws) {
      const socket = this.ws;
      this.ws = null;
      this.detachSocket(socket);
      try {
        socket.close(1000, "Client disconnect");
      } catch {
        // Ignore close errors on already-closed sockets
      }
    }
    this.options.onStatusChange?.("disconnected");
  }
}
