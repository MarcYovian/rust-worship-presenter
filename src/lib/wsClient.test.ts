import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import {
  WorshipWsClient,
  WS_CLOSE_AUTH_REVOKED,
  type ConnectionStatus,
  type WebSocketLike,
} from "./wsClient";
import type { ServerEvent } from "./types";

class FakeWebSocket implements WebSocketLike {
  readyState = 0; // CONNECTING
  onopen: ((event: unknown) => void) | null = null;
  onmessage: ((event: { data: unknown }) => void) | null = null;
  onclose: ((event: { code?: number; reason?: string }) => void) | null = null;
  onerror: ((event: unknown) => void) | null = null;
  sent: string[] = [];
  closeCalls: Array<{ code?: number; reason?: string }> = [];

  constructor(public readonly url: string) {}

  send(data: string): void {
    this.sent.push(data);
  }

  close(code?: number, reason?: string): void {
    this.closeCalls.push({ code, reason });
    if (this.readyState === 3) return;
    this.readyState = 3;
    this.onclose?.({ code: code ?? 1000, reason: reason ?? "" });
  }

  simulateOpen(): void {
    this.readyState = 1;
    this.onopen?.({});
  }

  simulateMessage(data: unknown): void {
    this.onmessage?.({ data });
  }

  simulateErrorAndClose(code = 1006, reason = "network drop"): void {
    this.onerror?.(new Error("socket error"));
    // Even if onclose fires again after close(), client must not double-schedule.
    this.onclose?.({ code, reason });
  }

  simulateServerClose(code: number, reason = ""): void {
    this.readyState = 3;
    this.onclose?.({ code, reason });
  }
}

describe("WorshipWsClient", () => {
  beforeEach(() => {
    vi.useFakeTimers();
  });

  afterEach(() => {
    vi.useRealTimers();
  });

  it("uses exponential backoff from 300ms up to 5000ms and resets on open", () => {
    const sockets: FakeWebSocket[] = [];
    const statuses: ConnectionStatus[] = [];

    const client = new WorshipWsClient({
      url: "ws://127.0.0.1:38450/ws/view",
      onEvent: () => {},
      onStatusChange: (s) => statuses.push(s),
      webSocketFactory: (url) => {
        const ws = new FakeWebSocket(url);
        sockets.push(ws);
        return ws;
      },
    });

    client.connect();
    expect(sockets).toHaveLength(1);
    expect(statuses).toEqual(["connecting"]);

    // Expected backoff sequence: 300, 600, 1200, 2400, 4800, 5000
    const expectedDelays = [300, 600, 1200, 2400, 4800, 5000];
    for (let i = 0; i < expectedDelays.length; i++) {
      const current = sockets[sockets.length - 1];
      current.simulateServerClose(1006);

      // Should NOT reconnect 1ms before scheduled delay
      vi.advanceTimersByTime(expectedDelays[i] - 1);
      expect(sockets).toHaveLength(i + 1);

      vi.advanceTimersByTime(1);
      expect(sockets).toHaveLength(i + 2);
    }

    // Successful open resets backoff back to 300ms
    const latest = sockets[sockets.length - 1];
    latest.simulateOpen();
    expect(statuses[statuses.length - 1]).toBe("connected");

    latest.simulateServerClose(1006);
    vi.advanceTimersByTime(299);
    expect(sockets).toHaveLength(expectedDelays.length + 1);
    vi.advanceTimersByTime(1);
    expect(sockets).toHaveLength(expectedDelays.length + 2);
  });

  it("guards duplicate connect() calls and double reconnect on onerror + onclose", () => {
    const sockets: FakeWebSocket[] = [];
    const client = new WorshipWsClient({
      url: "ws://127.0.0.1:38450/ws/view",
      onEvent: () => {},
      webSocketFactory: (url) => {
        const ws = new FakeWebSocket(url);
        sockets.push(ws);
        return ws;
      },
    });

    client.connect();
    client.connect();
    client.connect();
    expect(sockets).toHaveLength(1);

    sockets[0].simulateErrorAndClose();
    vi.advanceTimersByTime(300);
    // Exactly one reconnect socket spawned, not two
    expect(sockets).toHaveLength(2);
  });

  it("stops reconnecting and invokes onAuthRevoked on close code 4001", () => {
    const sockets: FakeWebSocket[] = [];
    const statuses: ConnectionStatus[] = [];
    const revokedReasons: string[] = [];

    const client = new WorshipWsClient({
      url: "ws://127.0.0.1:38450/ws/remote?token=abc",
      onEvent: () => {},
      onStatusChange: (s) => statuses.push(s),
      onAuthRevoked: (reason) => revokedReasons.push(reason),
      webSocketFactory: (url) => {
        const ws = new FakeWebSocket(url);
        sockets.push(ws);
        return ws;
      },
    });

    client.connect();
    sockets[0].simulateOpen();
    sockets[0].simulateServerClose(WS_CLOSE_AUTH_REVOKED, "Session revoked");

    expect(revokedReasons).toEqual(["Session revoked"]);
    expect(statuses[statuses.length - 1]).toBe("disconnected");

    vi.advanceTimersByTime(10000);
    expect(sockets).toHaveLength(1);
  });

  it("parses valid ServerEvent messages, ignores malformed JSON, sends commands, and honors manual disconnect", () => {
    const sockets: FakeWebSocket[] = [];
    const events: ServerEvent[] = [];
    const consoleSpy = vi.spyOn(console, "error").mockImplementation(() => {});

    const client = new WorshipWsClient({
      url: "ws://127.0.0.1:38450/ws/remote?token=valid",
      onEvent: (ev) => events.push(ev),
      webSocketFactory: (url) => {
        const ws = new FakeWebSocket(url);
        sockets.push(ws);
        return ws;
      },
    });

    client.connect();
    expect(client.sendCommand({ type: "NextSlide" })).toBe(false);

    sockets[0].simulateOpen();
    expect(client.sendCommand({ type: "NextSlide" })).toBe(true);
    expect(sockets[0].sent).toEqual([JSON.stringify({ type: "NextSlide" })]);

    sockets[0].simulateMessage(
      JSON.stringify({ type: "Error", code: "INVALID_COMMAND", message: "bad cmd" })
    );
    sockets[0].simulateMessage("{not valid json");
    expect(events).toHaveLength(1);
    expect(events[0]).toEqual({ type: "Error", code: "INVALID_COMMAND", message: "bad cmd" });

    client.disconnect();
    vi.advanceTimersByTime(10000);
    expect(sockets).toHaveLength(1);

    consoleSpy.mockRestore();
  });
});
