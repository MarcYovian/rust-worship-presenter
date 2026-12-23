import { expect, test } from "@playwright/test";
import {
  attachErrorCollector,
  loginRemote,
  startRwpServer,
  type RwpServerHandle,
} from "./helpers/rwpServer";

test.describe("Offline Songs, Indonesian Bible (TB), & Announcement Flow", () => {
  let server: RwpServerHandle;

  test.beforeAll(async () => {
    server = await startRwpServer();
  });

  test.afterAll(async () => {
    await server?.stop();
  });

  test("renders imported songs, Indonesian Bible verses with references, and announcements across all views", async ({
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

      const select = remotePage.getByTestId("remote-item-select");
      await expect(select).toBeVisible();

      const options = await select.locator("option").evaluateAll((els) =>
        els.map((el) => ({
          value: (el as HTMLOptionElement).value,
          label: (el.textContent ?? "").trim(),
        }))
      );

      // Should contain multiple imported songs + Bible item + Announcement item
      expect(options.length).toBeGreaterThanOrEqual(5);

      const bibleOption = options.find((o) =>
        /yohanes|mazmur|kejadian|korintus|roma|filipi|alkitab|firman|3:16/i.test(o.label)
      );
      expect(
        bibleOption,
        `Expected an Indonesian Bible item in schedule options: ${JSON.stringify(options)}`
      ).toBeDefined();

      const announcementOption = options.find((o) =>
        /pengumuman|warta|announcement|info/i.test(o.label)
      );
      expect(
        announcementOption,
        `Expected an Announcement item in schedule options: ${JSON.stringify(options)}`
      ).toBeDefined();

      const songOption = options.find(
        (o) => o.value !== bibleOption!.value && o.value !== announcementOption!.value
      );
      expect(songOption).toBeDefined();

      // 1. Verify Song display
      await select.selectOption(songOption!.value);
      await expect(projectorPage.getByTestId("slide-text")).not.toHaveText("");
      const songSlideText = (await projectorPage.getByTestId("slide-text").innerText()).trim();
      const songFirstLine = songSlideText.split("\n")[0].trim();
      await expect(obsPage.getByTestId("obs-slide-text")).toContainText(songFirstLine);
      await expect(stagePage.getByTestId("stage-active-text")).toContainText(songFirstLine);

      // 2. Verify Indonesian Bible verse + reference label on /projector, /obs, and /stage
      await select.selectOption(bibleOption!.value);
      await expect(projectorPage.getByTestId("slide-reference")).toBeVisible();
      const projRef = (await projectorPage.getByTestId("slide-reference").innerText()).trim();
      expect(projRef).toMatch(/\d+:\d+/);

      await expect(obsPage.getByTestId("obs-slide-reference")).toBeVisible();
      await expect(obsPage.getByTestId("obs-slide-reference")).toHaveText(projRef);
      await expect(stagePage.getByTestId("stage-reference")).toBeVisible();
      await expect(stagePage.getByTestId("stage-reference")).toHaveText(projRef);

      const verseText = (await projectorPage.getByTestId("slide-text").innerText()).trim();
      expect(verseText.length).toBeGreaterThan(20);
      // Verify OBS lower-third auto-fit stays within readable floor (>= 24px) and <= 40px
      const obsFontSizeAttr = await obsPage
        .getByTestId("obs-lower-third")
        .getAttribute("data-font-size");
      const obsFontSize = Number(obsFontSizeAttr);
      expect(obsFontSize).toBeGreaterThanOrEqual(24);
      expect(obsFontSize).toBeLessThanOrEqual(40);

      // 3. Verify Announcement slide
      await select.selectOption(announcementOption!.value);
      await expect(projectorPage.getByTestId("slide-text")).not.toHaveText(verseText);
      const announcementText = (await projectorPage.getByTestId("slide-text").innerText()).trim();
      expect(announcementText.length).toBeGreaterThan(5);
      const annFirstLine = announcementText.split("\n")[0].trim();
      await expect(obsPage.getByTestId("obs-slide-text")).toContainText(annFirstLine);
      await expect(stagePage.getByTestId("stage-active-text")).toContainText(annFirstLine);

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
