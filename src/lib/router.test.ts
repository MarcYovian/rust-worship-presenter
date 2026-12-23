import { describe, expect, it } from "vitest";
import {
  applyRouteDocumentClasses,
  getSyncTauriWindowLabel,
  resolveRoute,
  resolveRouteFromPath,
} from "./router";
import { resolveMediaUrl, resolveServerOrigin, resolveWsUrl } from "./runtime";

describe("router", () => {
  it("resolves all 5 URL routes cleanly", () => {
    expect(resolveRouteFromPath("/")).toBe("operator");
    expect(resolveRouteFromPath("/projector")).toBe("projector");
    expect(resolveRouteFromPath("/projector/live")).toBe("projector");
    expect(resolveRouteFromPath("/obs")).toBe("obs");
    expect(resolveRouteFromPath("/OBS/")).toBe("obs");
    expect(resolveRouteFromPath("/stage")).toBe("stage");
    expect(resolveRouteFromPath("/remote")).toBe("remote");
    expect(resolveRouteFromPath("/unknown")).toBe("operator");
  });

  it("prioritizes Tauri window label 'projector' over root URL path", () => {
    expect(resolveRoute("/", "projector")).toBe("projector");
    expect(resolveRoute("/", "operator")).toBe("operator");
    expect(resolveRoute("/obs", null)).toBe("obs");
  });

  it("extracts Tauri window label safely and returns null outside Tauri", () => {
    expect(getSyncTauriWindowLabel(undefined)).toBeNull();
    expect(getSyncTauriWindowLabel({})).toBeNull();
    expect(
      getSyncTauriWindowLabel({
        __TAURI_INTERNALS__: {
          metadata: { currentWindow: { label: "projector" } },
        },
      })
    ).toBe("projector");
  });

  it("applies and removes obs-transparent class synchronously", () => {
    const classes = new Set<string>();
    const fakeDoc = {
      documentElement: {
        classList: {
          add: (c: string) => classes.add(c),
          remove: (c: string) => classes.delete(c),
        },
      },
    } as unknown as Pick<Document, "documentElement">;

    applyRouteDocumentClasses("obs", fakeDoc);
    expect(classes.has("obs-transparent")).toBe(true);

    applyRouteDocumentClasses("operator", fakeDoc);
    expect(classes.has("obs-transparent")).toBe(false);
  });
});

describe("runtime URL helpers", () => {
  it("resolves browser-served Axum origin vs Tauri local origin", () => {
    const browserLoc = {
      protocol: "http:",
      hostname: "192.168.1.25",
      host: "192.168.1.25:38450",
      port: "38450",
      origin: "http://192.168.1.25:38450",
    };

    expect(resolveServerOrigin(38450, browserLoc, false)).toBe("http://192.168.1.25:38450");
    expect(resolveWsUrl("/ws/view", 38450, browserLoc, false)).toBe(
      "ws://192.168.1.25:38450/ws/view"
    );
    expect(resolveMediaUrl("bg.mp4", 38450, browserLoc, false)).toBe(
      "http://192.168.1.25:38450/media/bg.mp4"
    );

    expect(resolveServerOrigin(38450, browserLoc, true)).toBe("http://127.0.0.1:38450");
    expect(resolveMediaUrl("../secret.txt", 38450, browserLoc, false)).toBeNull();
  });
});
