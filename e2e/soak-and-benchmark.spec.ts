import { performance } from "node:perf_hooks";
import { expect, test } from "@playwright/test";
import {
  attachErrorCollector,
  loginRemote,
  startRwpServer,
  type RwpServerHandle,
} from "./helpers/rwpServer";

function percentile(sorted: number[], p: number): number {
  if (sorted.length === 0) return 0;
  const idx = Math.min(sorted.length - 1, Math.ceil((p / 100) * sorted.length) - 1);
  return sorted[Math.max(0, idx)];
}

test.describe("T037 / SC-001 & SC-002 Automated Soak, Latency & Workflow Verification", () => {
  let server: RwpServerHandle;

  test.afterEach(async () => {
    await server?.stop();
  });

  test("SC-001 (< 5 min): boots offline server with >= 5 songs + Bible, connects all views via PIN, and completes 5-song workflow", async ({
    browser,
  }) => {
    const startMs = performance.now();

    server = await startRwpServer();

    const remoteCtx = await browser.newContext({ viewport: { width: 390, height: 844 } });
    const projectorCtx = await browser.newContext({ viewport: { width: 1280, height: 720 } });
    const obsCtx = await browser.newContext({ viewport: { width: 1280, height: 720 } });
    const stageCtx = await browser.newContext({ viewport: { width: 1280, height: 720 } });

    const remotePage = await remoteCtx.newPage();
    const projectorPage = await projectorCtx.newPage();
    const obsPage = await obsCtx.newPage();
    const stagePage = await stageCtx.newPage();

    const collectors = [
      attachErrorCollector(remotePage, "sc001-remote"),
      attachErrorCollector(projectorPage, "sc001-projector"),
      attachErrorCollector(obsPage, "sc001-obs"),
      attachErrorCollector(stagePage, "sc001-stage"),
    ];

    try {
      await Promise.all([
        projectorPage.goto(`${server.baseUrl}/projector`, { waitUntil: "domcontentloaded" }),
        obsPage.goto(`${server.baseUrl}/obs`, { waitUntil: "domcontentloaded" }),
        stagePage.goto(`${server.baseUrl}/stage`, { waitUntil: "domcontentloaded" }),
      ]);
      await loginRemote(remotePage, server.baseUrl, server.pin);

      const select = remotePage.getByTestId("remote-item-select");
      const options = await select.locator("option").evaluateAll((els) =>
        els.map((el) => ({
          value: (el as HTMLOptionElement).value,
          label: (el.textContent ?? "").trim(),
        }))
      );

      // Step through at least 5 items in the worship schedule from first slide to last slide
      const itemsToRun = options.slice(0, Math.min(5, options.length));
      expect(itemsToRun.length).toBeGreaterThanOrEqual(5);

      let totalSlidesPresented = 0;
      for (const item of itemsToRun) {
        await select.selectOption(item.value);
        await expect(projectorPage.getByTestId("slide-text")).not.toHaveText("");
        const slideCount = await remotePage.getByTestId("remote-slide-item").count();
        expect(slideCount).toBeGreaterThan(0);

        for (let s = 0; s < slideCount; s++) {
          await remotePage.locator(`[data-testid="remote-slide-item"][data-slide-index="${s}"]`).click();
          await expect(remotePage.getByTestId("remote-slide-counter")).toContainText(
            `Slide ${s + 1} of ${slideCount}`
          );
          totalSlidesPresented++;
        }
      }

      const elapsedMs = performance.now() - startMs;
      console.log(
        `[SC-001 METRICS] items=${itemsToRun.length} slides_presented=${totalSlidesPresented} elapsed_ms=${elapsedMs.toFixed(1)} (target < 300000 ms)`
      );
      expect(elapsedMs).toBeLessThan(300_000);

      for (const collector of collectors) {
        collector.assertClean();
      }
    } finally {
      await Promise.allSettled([
        remoteCtx.close(),
        projectorCtx.close(),
        obsCtx.close(),
        stageCtx.close(),
      ]);
    }
  });

  test("SC-002 Soak: sustained rapid multi-client slide & mode switching with latency P50/P95/Max, zero disconnects, and stable RSS", async ({
    browser,
  }) => {
    server = await startRwpServer();

    const remoteCtx = await browser.newContext({ viewport: { width: 390, height: 844 } });
    const projectorCtx = await browser.newContext({ viewport: { width: 1280, height: 720 } });
    const obsCtx = await browser.newContext({ viewport: { width: 1280, height: 720 } });
    const stageCtx = await browser.newContext({ viewport: { width: 1280, height: 720 } });

    const remotePage = await remoteCtx.newPage();
    const projectorPage = await projectorCtx.newPage();
    const obsPage = await obsCtx.newPage();
    const stagePage = await stageCtx.newPage();

    const collectors = [
      attachErrorCollector(remotePage, "soak-remote"),
      attachErrorCollector(projectorPage, "soak-projector"),
      attachErrorCollector(obsPage, "soak-obs"),
      attachErrorCollector(stagePage, "soak-stage"),
    ];

    try {
      await Promise.all([
        projectorPage.goto(`${server.baseUrl}/projector`, { waitUntil: "domcontentloaded" }),
        obsPage.goto(`${server.baseUrl}/obs`, { waitUntil: "domcontentloaded" }),
        stagePage.goto(`${server.baseUrl}/stage`, { waitUntil: "domcontentloaded" }),
      ]);
      await loginRemote(remotePage, server.baseUrl, server.pin);

      await expect(stagePage.getByTestId("connection-pill")).toHaveAttribute(
        "data-status",
        "connected"
      );

      // Single monotonic Node.js clock for cross-context browser-to-browser WS->DOM latency
      let pendingExpectedCounter: string | null = null;
      let pendingClickTs = 0;
      let resolvePendingSync: ((latencyMs: number) => void) | null = null;

      await remotePage.exposeFunction("__rwpRecordRemoteClick", () => {
        pendingClickTs = performance.now();
      });
      await stagePage.exposeFunction("__rwpRecordStageCounter", (counterText: string) => {
        if (
          pendingExpectedCounter &&
          counterText.trim() === pendingExpectedCounter &&
          resolvePendingSync
        ) {
          const dt = Math.max(0, performance.now() - pendingClickTs);
          const done = resolvePendingSync;
          resolvePendingSync = null;
          pendingExpectedCounter = null;
          done(dt);
        }
      });

      // Track any unexpected WS disconnects and DOM counter mutations across live views
      await Promise.all([
        remotePage.evaluate(() => {
          const w = window as unknown as Record<string, unknown>;
          w.__disconnects = 0;
          const pill = document.querySelector('[data-testid="connection-pill"]');
          if (pill) {
            new MutationObserver(() => {
              if (pill.getAttribute("data-status") !== "connected") {
                w.__disconnects = (w.__disconnects as number) + 1;
              }
            }).observe(pill, { attributes: true, attributeFilter: ["data-status"] });
          }
          document.addEventListener(
            "click",
            () => {
              void (w.__rwpRecordRemoteClick as () => Promise<void>)();
            },
            true
          );
        }),
        stagePage.evaluate(() => {
          const w = window as unknown as Record<string, unknown>;
          w.__disconnects = 0;
          const pill = document.querySelector('[data-testid="connection-pill"]');
          if (pill) {
            new MutationObserver(() => {
              if (pill.getAttribute("data-status") !== "connected") {
                w.__disconnects = (w.__disconnects as number) + 1;
              }
            }).observe(pill, { attributes: true, attributeFilter: ["data-status"] });
          }
          const counter = document.querySelector('[data-testid="stage-slide-counter"]');
          if (counter) {
            new MutationObserver(() => {
              void (w.__rwpRecordStageCounter as (t: string) => Promise<void>)(
                counter.textContent ?? ""
              );
            }).observe(counter, { childList: true, characterData: true, subtree: true });
          }
        }),
      ]);

      const slideCount = await remotePage.getByTestId("remote-slide-item").count();
      expect(slideCount).toBeGreaterThanOrEqual(4);

      const rssBeforeKb = server.readRssKb();
      const browserSyncLatenciesMs: number[] = [];
      const iterations = 120;

      for (let i = 0; i < iterations; i++) {
        // Every 20 iterations, exercise ClearText -> BlackScreen -> Logo -> Live cycle
        if (i > 0 && i % 20 === 0) {
          await remotePage.getByTestId("remote-btn-clear").click();
          await expect(obsPage.getByTestId("obs-lower-third")).toHaveAttribute(
            "data-visible",
            "false"
          );
          await remotePage.getByTestId("remote-btn-black").click();
          await expect(projectorPage.getByTestId("projector-black-overlay")).toHaveAttribute(
            "data-active",
            "true"
          );
          await remotePage.getByTestId("remote-btn-logo").click();
          await expect(projectorPage.getByTestId("projector-logo-overlay")).toHaveAttribute(
            "data-active",
            "true"
          );
          await remotePage.getByTestId("lock-banner").click();
          await expect(projectorPage.getByTestId("slide-renderer")).toHaveAttribute(
            "data-display-mode",
            "Live"
          );
        }

        const targetIdx = (i + 1) % slideCount;
        const expectedCounter = `${targetIdx + 1}/${slideCount}`;

        const syncPromise = new Promise<number>((resolve, reject) => {
          const timer = setTimeout(
            () => reject(new Error(`Stage sync timeout waiting for ${expectedCounter}`)),
            5000
          );
          pendingExpectedCounter = expectedCounter;
          resolvePendingSync = (dt) => {
            clearTimeout(timer);
            resolve(dt);
          };
        });

        pendingClickTs = performance.now();
        await remotePage
          .locator(`[data-testid="remote-slide-item"][data-slide-index="${targetIdx}"]`)
          .click();
        const dt = await syncPromise;
        browserSyncLatenciesMs.push(dt);
      }

      // Final consistency assertion across all 4 surfaces
      const finalStageText = (await stagePage.getByTestId("stage-active-text").innerText()).trim();
      const finalFirstLine = finalStageText.split("\n")[0].trim();
      await expect(projectorPage.getByTestId("slide-text")).toContainText(finalFirstLine);
      await expect(obsPage.getByTestId("obs-slide-text")).toContainText(finalFirstLine);

      const remoteDisconnects = await remotePage.evaluate(
        () => (window as unknown as Record<string, number>).__disconnects
      );
      const stageDisconnects = await stagePage.evaluate(
        () => (window as unknown as Record<string, number>).__disconnects
      );

      const rssAfterKb = server.readRssKb();
      const sorted = [...browserSyncLatenciesMs].sort((a, b) => a - b);
      expect(sorted.length).toBeGreaterThanOrEqual(iterations - 5);
      const p50 = percentile(sorted, 50);
      const p95 = percentile(sorted, 95);
      const max = sorted[sorted.length - 1] ?? 0;

      console.log(
        `[SC-002 SOAK METRICS] ops=${iterations} (+6 mode cycles) browser_ws_dom_p50_ms=${p50.toFixed(2)} browser_ws_dom_p95_ms=${p95.toFixed(2)} browser_ws_dom_max_ms=${max.toFixed(2)} remote_disconnects=${remoteDisconnects} stage_disconnects=${stageDisconnects} rss_before_kb=${rssBeforeKb} rss_after_kb=${rssAfterKb}`
      );

      expect(p95, "NFR-001/SC-002 browser WS->DOM P95 latency must stay under 50ms").toBeLessThan(
        50
      );

      expect(remoteDisconnects).toBe(0);
      expect(stageDisconnects).toBe(0);
      if (rssBeforeKb !== null && rssAfterKb !== null) {
        const rssDeltaKb = rssAfterKb - rssBeforeKb;
        // Ensure zero memory leak / runaway growth during soak (< 25 MB delta)
        expect(rssDeltaKb).toBeLessThan(25 * 1024);
      }

      for (const collector of collectors) {
        collector.assertClean();
      }
    } finally {
      await Promise.allSettled([
        remoteCtx.close(),
        projectorCtx.close(),
        obsCtx.close(),
        stageCtx.close(),
      ]);
    }
  });
});
