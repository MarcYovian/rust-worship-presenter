import * as fs from "node:fs";
import * as path from "node:path";
import { expect, test } from "@playwright/test";
import {
  attachErrorCollector,
  loginRemote,
  startRwpServer,
  type RwpServerHandle,
} from "./helpers/rwpServer";

test.describe("Multi-Surface Sync & Surface Compliance", () => {
  let server: RwpServerHandle;

  test.beforeAll(async () => {
    server = await startRwpServer();
  });

  test.afterAll(async () => {
    await server?.stop();
  });

  test("syncs /remote commands simultaneously to /projector, /obs, /stage, and / with strict surface rules", async ({
    browser,
  }) => {
    const remoteCtx = await browser.newContext({ viewport: { width: 390, height: 844 } });
    const projectorCtx = await browser.newContext({ viewport: { width: 1280, height: 720 } });
    const obsCtx = await browser.newContext({ viewport: { width: 1280, height: 720 } });
    const stageCtx = await browser.newContext({ viewport: { width: 1280, height: 720 } });
    const operatorCtx = await browser.newContext({ viewport: { width: 1440, height: 900 } });

    const remotePage = await remoteCtx.newPage();
    const projectorPage = await projectorCtx.newPage();
    const obsPage = await obsCtx.newPage();
    const stagePage = await stageCtx.newPage();
    const operatorPage = await operatorCtx.newPage();

    const collectors = [
      attachErrorCollector(remotePage, "remote"),
      attachErrorCollector(projectorPage, "projector"),
      attachErrorCollector(obsPage, "obs"),
      attachErrorCollector(stagePage, "stage"),
      attachErrorCollector(operatorPage, "operator"),
    ];

    try {
      await Promise.all([
        projectorPage.goto(`${server.baseUrl}/projector`, { waitUntil: "domcontentloaded" }),
        obsPage.goto(`${server.baseUrl}/obs`, { waitUntil: "domcontentloaded" }),
        stagePage.goto(`${server.baseUrl}/stage`, { waitUntil: "domcontentloaded" }),
        operatorPage.goto(`${server.baseUrl}/`, { waitUntil: "domcontentloaded" }),
      ]);

      await loginRemote(remotePage, server.baseUrl, server.pin);

      // Verify initial slide loaded and synced across all views
      await expect(projectorPage.getByTestId("slide-text")).not.toHaveText("");
      const initialSlideText = (await projectorPage.getByTestId("slide-text").innerText()).trim();
      expect(initialSlideText.length).toBeGreaterThan(5);

      const firstLine = initialSlideText.split("\n")[0].trim();
      await expect(obsPage.getByTestId("obs-slide-text")).toContainText(firstLine);
      await expect(stagePage.getByTestId("stage-active-text")).toContainText(firstLine);
      await expect(stagePage.getByTestId("connection-pill")).toHaveAttribute(
        "data-status",
        "connected"
      );
      await expect(operatorPage.getByTestId("operator-view")).toBeVisible();
      await expect(operatorPage.getByTestId("connection-pill")).toHaveAttribute(
        "data-status",
        "connected"
      );

      // Verify WebKitGTK/dark-mode <select> styling regression guard
      const remoteSelectAudit = await remotePage.evaluate(() => {
        const el = document.querySelector('[data-testid="remote-item-select"]') as HTMLSelectElement | null;
        if (!el) return null;
        const s = getComputedStyle(el);
        return {
          colorScheme: getComputedStyle(document.documentElement).colorScheme,
          appearance: s.appearance,
          backgroundColor: s.backgroundColor,
          color: s.color,
        };
      });
      expect(remoteSelectAudit).not.toBeNull();
      expect(remoteSelectAudit?.colorScheme).toContain("dark");
      expect(remoteSelectAudit?.appearance).toBe("none");
      expect(remoteSelectAudit?.backgroundColor).toBe("rgb(26, 33, 48)");
      expect(remoteSelectAudit?.color).toBe("rgb(248, 250, 252)");

      // Open Themes tab in Operator bottom drawer so theme/OBS <select> elements mount
      await operatorPage.getByRole("button", { name: "Themes (Proyektor & OBS)" }).click();
      await expect(operatorPage.locator("select").first()).toBeVisible();

      const operatorSelectAudit = await operatorPage.evaluate(() => {
        const selects = Array.from(document.querySelectorAll("select"));
        return {
          colorScheme: getComputedStyle(document.documentElement).colorScheme,
          styles: selects.map((el) => {
            const s = getComputedStyle(el);
            return {
              appearance: s.appearance,
              backgroundColor: s.backgroundColor,
              color: s.color,
            };
          }),
        };
      });
      expect(operatorSelectAudit.colorScheme).toContain("dark");
      expect(operatorSelectAudit.styles.length).toBeGreaterThan(0);
      for (const st of operatorSelectAudit.styles) {
        expect(st.appearance).toBe("none");
        expect(st.backgroundColor).toBe("rgb(26, 33, 48)");
        expect(st.color).toBe("rgb(248, 250, 252)");
      }

      // Assert /obs strict transparency and zero control UI / connection pills / scrollbars
      const obsAudit = await obsPage.evaluate(() => {
        const htmlStyle = getComputedStyle(document.documentElement);
        const bodyStyle = getComputedStyle(document.body);
        const mainEl = document.querySelector('[data-testid="obs-overlay"]');
        const mainStyle = mainEl ? getComputedStyle(mainEl) : null;
        return {
          hasTransparentClass: document.documentElement.classList.contains("obs-transparent"),
          htmlBg: htmlStyle.backgroundColor,
          bodyBg: bodyStyle.backgroundColor,
          mainBg: mainStyle?.backgroundColor ?? null,
          interactiveCount: document.querySelectorAll("button, input, select, textarea, a").length,
          pillCount: document.querySelectorAll('[data-testid="connection-pill"]').length,
          lockBannerCount: document.querySelectorAll('[data-testid="lock-banner"]').length,
          hasHorizontalOverflow: document.documentElement.scrollWidth > window.innerWidth,
          hasVerticalOverflow: document.documentElement.scrollHeight > window.innerHeight,
        };
      });

      expect(obsAudit.hasTransparentClass).toBe(true);
      expect(obsAudit.htmlBg).toBe("rgba(0, 0, 0, 0)");
      expect(obsAudit.bodyBg).toBe("rgba(0, 0, 0, 0)");
      expect(obsAudit.mainBg).toBe("rgba(0, 0, 0, 0)");
      expect(obsAudit.interactiveCount).toBe(0);
      expect(obsAudit.pillCount).toBe(0);
      expect(obsAudit.lockBannerCount).toBe(0);
      expect(obsAudit.hasHorizontalOverflow).toBe(false);
      expect(obsAudit.hasVerticalOverflow).toBe(false);

      // Assert /stage strict read-only pure black canvas with NEXT preview and live clock
      const stageAudit = await stagePage.evaluate(() => {
        const mainEl = document.querySelector('[data-testid="stage-display"]');
        return {
          mainBg: mainEl ? getComputedStyle(mainEl).backgroundColor : null,
          interactiveCount: document.querySelectorAll("button, input, select, textarea").length,
        };
      });
      expect(stageAudit.mainBg).toBe("rgb(0, 0, 0)");
      expect(stageAudit.interactiveCount).toBe(0);
      await expect(stagePage.getByTestId("stage-clock")).toHaveText(/^\d{2}:\d{2}:\d{2}$/);
      await expect(stagePage.getByTestId("stage-next-text")).not.toHaveText("");

      // Click NEXT on /remote -> assert simultaneous update across /projector, /obs, /stage
      await remotePage.getByTestId("remote-btn-next").click();
      await expect(remotePage.getByTestId("remote-slide-counter")).toContainText("Slide 2 of");
      await expect(projectorPage.getByTestId("slide-text")).not.toHaveText(initialSlideText);
      const slide2Text = (await projectorPage.getByTestId("slide-text").innerText()).trim();
      const slide2FirstLine = slide2Text.split("\n")[0].trim();
      await expect(obsPage.getByTestId("obs-slide-text")).toContainText(slide2FirstLine);
      await expect(stagePage.getByTestId("stage-active-text")).toContainText(slide2FirstLine);

      // Click PREV on /remote -> returns to slide 1 everywhere
      await remotePage.getByTestId("remote-btn-prev").click();
      await expect(remotePage.getByTestId("remote-slide-counter")).toContainText("Slide 1 of");
      await expect(projectorPage.getByTestId("slide-text")).toHaveText(initialSlideText);
      await expect(obsPage.getByTestId("obs-slide-text")).toContainText(firstLine);
      await expect(stagePage.getByTestId("stage-active-text")).toContainText(firstLine);

      // Jump directly to Chorus chip on /remote
      const chorusChip = remotePage
        .locator('[data-testid="remote-section-chip"]')
        .filter({ hasText: /Chorus/i })
        .first();
      await expect(chorusChip).toBeVisible();
      await chorusChip.click();

      await expect(stagePage.getByTestId("stage-section-label")).toContainText(/Chorus/i);
      const chorusText = (await projectorPage.getByTestId("slide-text").innerText()).trim();
      expect(chorusText).not.toBe(initialSlideText);
      const chorusFirstLine = chorusText.split("\n")[0].trim();
      await expect(obsPage.getByTestId("obs-slide-text")).toContainText(chorusFirstLine);
      await expect(stagePage.getByTestId("stage-active-text")).toContainText(chorusFirstLine);

      // Capture full-window screenshots for swarm timeline if requested
      const screenshotDir = process.env.E2E_SCREENSHOT_DIR;
      if (screenshotDir) {
        fs.mkdirSync(screenshotDir, { recursive: true });
        // Allow 180ms crossfade animations to settle cleanly
        await projectorPage.waitForTimeout(250);
        await remotePage.screenshot({
          path: path.join(screenshotDir, "01-mobile-remote.png"),
          fullPage: false,
        });
        await projectorPage.screenshot({
          path: path.join(screenshotDir, "02-projector-fullscreen.png"),
          fullPage: false,
        });
        // Capture /obs with true transparent background (omitBackground: true)
        await obsPage.screenshot({
          path: path.join(screenshotDir, "03-obs-transparent-overlay.png"),
          fullPage: false,
          omitBackground: true,
        });
        await stagePage.screenshot({
          path: path.join(screenshotDir, "04-stage-display.png"),
          fullPage: false,
        });
        // Also switch Operator preview to OBS tab momentarily or capture full Operator workspace
        await operatorPage.screenshot({
          path: path.join(screenshotDir, "05-operator-desktop.png"),
          fullPage: false,
        });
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
        operatorCtx.close(),
      ]);
    }
  });
});
