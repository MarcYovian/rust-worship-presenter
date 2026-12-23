import { expect, test } from "@playwright/test";
import {
  attachErrorCollector,
  loginRemote,
  startRwpServer,
  type RwpServerHandle,
} from "./helpers/rwpServer";

test.describe("FR-005 Display Mode Rules: BlackScreen / Logo Lock vs ClearText Auto-Live", () => {
  let server: RwpServerHandle;

  test.beforeAll(async () => {
    server = await startRwpServer();
  });

  test.afterAll(async () => {
    await server?.stop();
  });

  test("keeps BlackScreen and Logo locked across slide navigation while Stage updates, and auto-returns ClearText to Live", async ({
    browser,
  }) => {
    const remoteCtx = await browser.newContext({ viewport: { width: 390, height: 844 } });
    const projectorCtx = await browser.newContext({ viewport: { width: 1280, height: 720 } });
    const obsCtx = await browser.newContext({ viewport: { width: 1280, height: 720 } });
    const stageCtx = await browser.newContext({ viewport: { width: 1280, height: 720 } });

    const remotePage = await remoteCtx.newPage();
    const projectorPage = await projectorCtx.newPage();
    const obsPage = await obsCtx.newPage();
    const stagePage = await stageCtx.newPage();

    const collectors = [
      attachErrorCollector(remotePage, "remote"),
      attachErrorCollector(projectorPage, "projector"),
      attachErrorCollector(obsPage, "obs"),
      attachErrorCollector(stagePage, "stage"),
    ];

    try {
      await Promise.all([
        projectorPage.goto(`${server.baseUrl}/projector`, { waitUntil: "domcontentloaded" }),
        obsPage.goto(`${server.baseUrl}/obs`, { waitUntil: "domcontentloaded" }),
        stagePage.goto(`${server.baseUrl}/stage`, { waitUntil: "domcontentloaded" }),
      ]);
      await loginRemote(remotePage, server.baseUrl, server.pin);

      await expect(projectorPage.getByTestId("slide-renderer")).toHaveAttribute(
        "data-display-mode",
        "Live"
      );
      const slide1Text = (await stagePage.getByTestId("stage-active-text").innerText()).trim();

      // --- 1. BlackScreen Lock ---
      await remotePage.getByTestId("remote-btn-black").click();
      await expect(remotePage.getByTestId("lock-banner")).toBeVisible();
      await expect(remotePage.getByTestId("lock-banner")).toContainText(/BLACK SCREEN/i);
      await expect(projectorPage.getByTestId("slide-renderer")).toHaveAttribute(
        "data-display-mode",
        "BlackScreen"
      );
      await expect(projectorPage.getByTestId("projector-black-overlay")).toHaveAttribute(
        "data-active",
        "true"
      );
      await expect(obsPage.getByTestId("obs-lower-third")).toHaveAttribute("data-visible", "false");
      await expect(obsPage.getByTestId("obs-lower-third")).toHaveCSS("opacity", "0");

      // Navigate NEXT while BlackScreen is active -> MUST stay locked, while /stage updates underneath!
      await remotePage.getByTestId("remote-btn-next").click();
      await expect(stagePage.getByTestId("stage-active-text")).not.toHaveText(slide1Text);
      const slide2Text = (await stagePage.getByTestId("stage-active-text").innerText()).trim();
      expect(slide2Text).not.toBe(slide1Text);

      await expect(remotePage.getByTestId("lock-banner")).toBeVisible();
      await expect(projectorPage.getByTestId("slide-renderer")).toHaveAttribute(
        "data-display-mode",
        "BlackScreen"
      );
      await expect(projectorPage.getByTestId("projector-black-overlay")).toHaveAttribute(
        "data-active",
        "true"
      );
      await expect(obsPage.getByTestId("obs-lower-third")).toHaveAttribute("data-visible", "false");
      await expect(obsPage.getByTestId("obs-lower-third")).toHaveCSS("opacity", "0");

      // Unlock by clicking Lock Banner -> returns to Live with Slide 2 visible on Projector & OBS
      await remotePage.getByTestId("lock-banner").click();
      await expect(remotePage.getByTestId("lock-banner")).toHaveCount(0);
      await expect(projectorPage.getByTestId("slide-renderer")).toHaveAttribute(
        "data-display-mode",
        "Live"
      );
      await expect(projectorPage.getByTestId("projector-black-overlay")).toHaveAttribute(
        "data-active",
        "false"
      );
      const slide2FirstLine = slide2Text.split("\n")[0].trim();
      await expect(projectorPage.getByTestId("slide-text")).toContainText(slide2FirstLine);
      await expect(obsPage.getByTestId("obs-lower-third")).toHaveAttribute("data-visible", "true");
      await expect(obsPage.getByTestId("obs-lower-third")).toHaveCSS("opacity", "1");
      await expect(obsPage.getByTestId("obs-slide-text")).toContainText(slide2FirstLine);

      // --- 2. Logo Lock ---
      await remotePage.getByTestId("remote-btn-logo").click();
      await expect(remotePage.getByTestId("lock-banner")).toBeVisible();
      await expect(remotePage.getByTestId("lock-banner")).toContainText(/LOGO/i);
      await expect(projectorPage.getByTestId("slide-renderer")).toHaveAttribute(
        "data-display-mode",
        "Logo"
      );
      await expect(projectorPage.getByTestId("projector-logo-overlay")).toHaveAttribute(
        "data-active",
        "true"
      );
      await expect(obsPage.getByTestId("obs-lower-third")).toHaveAttribute("data-visible", "false");
      await expect(obsPage.getByTestId("obs-lower-third")).toHaveCSS("opacity", "0");

      // Navigate NEXT while Logo is active -> MUST stay locked on Logo while /stage advances to Slide 3
      await remotePage.getByTestId("remote-btn-next").click();
      await expect(stagePage.getByTestId("stage-active-text")).not.toHaveText(slide2Text);
      const slide3Text = (await stagePage.getByTestId("stage-active-text").innerText()).trim();
      expect(slide3Text).not.toBe(slide2Text);

      await expect(remotePage.getByTestId("lock-banner")).toBeVisible();
      await expect(projectorPage.getByTestId("slide-renderer")).toHaveAttribute(
        "data-display-mode",
        "Logo"
      );
      await expect(projectorPage.getByTestId("projector-logo-overlay")).toHaveAttribute(
        "data-active",
        "true"
      );
      await expect(obsPage.getByTestId("obs-lower-third")).toHaveCSS("opacity", "0");

      // Unlock Logo via Lock Banner -> returns to Live with Slide 3
      await remotePage.getByTestId("lock-banner").click();
      await expect(remotePage.getByTestId("lock-banner")).toHaveCount(0);
      await expect(projectorPage.getByTestId("slide-renderer")).toHaveAttribute(
        "data-display-mode",
        "Live"
      );
      const slide3FirstLine = slide3Text.split("\n")[0].trim();
      await expect(projectorPage.getByTestId("slide-text")).toContainText(slide3FirstLine);
      await expect(obsPage.getByTestId("obs-lower-third")).toHaveCSS("opacity", "1");
      await expect(obsPage.getByTestId("obs-slide-text")).toContainText(slide3FirstLine);

      // --- 3. ClearText Auto-Live ---
      await remotePage.getByTestId("remote-btn-clear").click();
      await expect(remotePage.getByTestId("lock-banner")).toHaveCount(0);
      await expect(projectorPage.getByTestId("slide-renderer")).toHaveAttribute(
        "data-display-mode",
        "ClearText"
      );
      await expect(projectorPage.getByTestId("slide-text-layer")).toHaveAttribute(
        "data-visible",
        "false"
      );
      await expect(projectorPage.getByTestId("slide-text-layer")).toHaveCSS("opacity", "0");
      await expect(projectorPage.getByTestId("projector-black-overlay")).toHaveAttribute(
        "data-active",
        "false"
      );
      await expect(obsPage.getByTestId("obs-lower-third")).toHaveAttribute("data-visible", "false");
      await expect(obsPage.getByTestId("obs-lower-third")).toHaveCSS("opacity", "0");

      // Navigate NEXT while ClearText is active -> MUST automatically return to Live!
      await remotePage.getByTestId("remote-btn-next").click();
      await expect(projectorPage.getByTestId("slide-renderer")).toHaveAttribute(
        "data-display-mode",
        "Live"
      );
      await expect(projectorPage.getByTestId("slide-text-layer")).toHaveAttribute(
        "data-visible",
        "true"
      );
      await expect(projectorPage.getByTestId("slide-text-layer")).toHaveCSS("opacity", "1");
      await expect(obsPage.getByTestId("obs-lower-third")).toHaveAttribute("data-visible", "true");
      await expect(obsPage.getByTestId("obs-lower-third")).toHaveCSS("opacity", "1");

      const slide4Text = (await projectorPage.getByTestId("slide-text").innerText()).trim();
      expect(slide4Text).not.toBe(slide3Text);
      const slide4FirstLine = slide4Text.split("\n")[0].trim();
      await expect(obsPage.getByTestId("obs-slide-text")).toContainText(slide4FirstLine);
      await expect(stagePage.getByTestId("stage-active-text")).toContainText(slide4FirstLine);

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
