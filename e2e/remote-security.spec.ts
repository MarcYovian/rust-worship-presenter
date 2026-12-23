import { expect, test } from "@playwright/test";
import { enterPinAndSubmit, loginRemote, startRwpServer } from "./helpers/rwpServer";

test.describe("Remote Security, Rate Limiting & Session Revocation", () => {
  test("blocks unauthenticated access, rejects wrong PIN (401), and triggers 429 after 5 failed attempts", async ({
    browser,
  }) => {
    const server = await startRwpServer();
    const remoteCtx = await browser.newContext({ viewport: { width: 390, height: 844 } });
    const projectorCtx = await browser.newContext({ viewport: { width: 1280, height: 720 } });
    const remotePage = await remoteCtx.newPage();
    const projectorPage = await projectorCtx.newPage();

    try {
      await projectorPage.goto(`${server.baseUrl}/projector`, { waitUntil: "domcontentloaded" });
      await expect(projectorPage.getByTestId("slide-text")).not.toHaveText("");
      const initialSlide = (await projectorPage.getByTestId("slide-text").innerText()).trim();

      // 1. Visiting /remote without PIN shows login screen only (no control buttons)
      await remotePage.goto(`${server.baseUrl}/remote`, { waitUntil: "domcontentloaded" });
      await expect(remotePage.getByTestId("remote-login-screen")).toBeVisible();
      await expect(remotePage.getByTestId("remote-btn-next")).toHaveCount(0);
      await expect(remotePage.getByTestId("remote-btn-black")).toHaveCount(0);

      const wrongPin = server.pin === "0000" ? "9999" : "0000";

      // 2. First 4 wrong attempts -> HTTP 401 ("PIN salah")
      for (let attempt = 1; attempt <= 4; attempt++) {
        const authRespPromise = remotePage.waitForResponse((r) =>
          r.url().includes("/api/remote/auth")
        );
        await enterPinAndSubmit(remotePage, wrongPin);
        const resp = await authRespPromise;
        expect(resp.status(), `Attempt ${attempt} should return 401`).toBe(401);
        await expect(remotePage.getByTestId("remote-auth-error")).toContainText(/PIN salah/i);
      }

      // 3. 5th failed attempt -> either 401 on 5th + 429 on 6th OR 429 directly on 5th (per rate-limit window semantics)
      let hit429 = false;
      for (let attempt = 5; attempt <= 6; attempt++) {
        const authRespPromise = remotePage.waitForResponse((r) =>
          r.url().includes("/api/remote/auth")
        );
        await enterPinAndSubmit(remotePage, wrongPin);
        const resp = await authRespPromise;
        if (resp.status() === 429) {
          hit429 = true;
          await expect(remotePage.getByTestId("remote-auth-error")).toContainText(
            /Terlalu banyak percobaan|60 detik/i
          );
          break;
        }
        expect(resp.status()).toBe(401);
      }
      expect(hit429, "Rate limiter MUST trigger HTTP 429 after 5 failed PIN attempts").toBe(true);

      // 4. Verify projector remained untouched throughout failed auth attempts
      await expect(projectorPage.getByTestId("slide-text")).toHaveText(initialSlide);
    } finally {
      await Promise.all([remoteCtx.close(), projectorCtx.close()]);
      await server.stop();
    }
  });

  test("regenerate-pin forcibly disconnects active /remote session (CloseFrame 4001) and requires new PIN", async ({
    browser,
  }) => {
    const server = await startRwpServer();
    const remoteCtx = await browser.newContext({ viewport: { width: 390, height: 844 } });
    const projectorCtx = await browser.newContext({ viewport: { width: 1280, height: 720 } });
    const remotePage = await remoteCtx.newPage();
    const projectorPage = await projectorCtx.newPage();
    const pageErrors: string[] = [];
    remotePage.on("pageerror", (err) => pageErrors.push(err.message));
    const consoleErrors: string[] = [];
    remotePage.on("console", (msg) => {
      if (msg.type() === "error" && !msg.text().includes("status of 401")) {
        consoleErrors.push(msg.text());
      }
    });

    try {
      await projectorPage.goto(`${server.baseUrl}/projector`, { waitUntil: "domcontentloaded" });
      await expect(projectorPage.getByTestId("slide-text")).not.toHaveText("");
      const slide1Text = (await projectorPage.getByTestId("slide-text").innerText()).trim();

      const oldPin = server.pin;
      await loginRemote(remotePage, server.baseUrl, oldPin);

      // Confirm active remote works before revocation
      await remotePage.getByTestId("remote-btn-next").click();
      await expect(projectorPage.getByTestId("slide-text")).not.toHaveText(slide1Text);
      const slide2Text = (await projectorPage.getByTestId("slide-text").innerText()).trim();

      // Trigger real server-side PIN regeneration via rwp_server stdin
      const newPin = await server.regeneratePin();
      expect(newPin).toMatch(/^\d{4}$/);

      // Active /remote page MUST be forcibly disconnected and returned to PIN login with revocation notice
      await expect(remotePage.getByTestId("remote-login-screen")).toBeVisible();
      await expect(remotePage.getByTestId("remote-revoked-banner")).toBeVisible();
      await expect(remotePage.getByTestId("remote-btn-next")).toHaveCount(0);

      // If newPin differs from oldPin (almost always; 9999/10000), oldPin MUST be rejected with 401
      if (newPin !== oldPin) {
        const oldAuthResp = remotePage.waitForResponse((r) =>
          r.url().includes("/api/remote/auth")
        );
        await enterPinAndSubmit(remotePage, oldPin);
        expect((await oldAuthResp).status()).toBe(401);
        await expect(remotePage.getByTestId("remote-auth-error")).toBeVisible();
      }

      // Logging in with the NEW regenerated PIN succeeds and controls projector again
      await enterPinAndSubmit(remotePage, newPin);
      await expect(remotePage.getByTestId("remote-btn-prev")).toBeVisible();
      await expect(remotePage.getByTestId("connection-pill")).toHaveAttribute(
        "data-status",
        "connected"
      );

      await remotePage.getByTestId("remote-btn-prev").click();
      await expect(projectorPage.getByTestId("slide-text")).toHaveText(slide1Text);
      expect(slide1Text).not.toBe(slide2Text);

      expect(pageErrors, "Zero uncaught JS exceptions on /remote during revocation").toEqual([]);
      expect(consoleErrors, "Zero unexpected console errors on /remote during revocation").toEqual(
        []
      );
    } finally {
      await Promise.all([remoteCtx.close(), projectorCtx.close()]);
      await server.stop();
    }
  });
});
