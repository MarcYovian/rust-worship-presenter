import { spawn, type ChildProcessWithoutNullStreams } from "node:child_process";
import * as fs from "node:fs";
import * as net from "node:net";
import * as os from "node:os";
import * as path from "node:path";
import * as readline from "node:readline";
import { expect, type Page, type Response } from "@playwright/test";

const REPO_ROOT = path.resolve(__dirname, "..", "..");

function resolveServerBinary(): string {
  if (process.env.RWP_SERVER_BIN && fs.existsSync(process.env.RWP_SERVER_BIN)) {
    return process.env.RWP_SERVER_BIN;
  }
  const candidates = [
    path.join(REPO_ROOT, "src-tauri", "target", "release", "rwp_server"),
    path.join(REPO_ROOT, "src-tauri", "target", "debug", "rwp_server"),
  ];
  for (const candidate of candidates) {
    if (fs.existsSync(candidate)) {
      return candidate;
    }
  }
  throw new Error(
    `rwp_server binary not found. Checked: ${candidates.join(", ")}. Build it first with cargo build --bin rwp_server.`
  );
}

async function allocateFreePort(): Promise<number> {
  return new Promise((resolve, reject) => {
    const srv = net.createServer();
    srv.unref();
    srv.on("error", reject);
    srv.listen(0, "127.0.0.1", () => {
      const addr = srv.address();
      if (!addr || typeof addr === "string") {
        srv.close();
        reject(new Error("Failed to allocate ephemeral TCP port"));
        return;
      }
      const { port } = addr;
      srv.close((err) => {
        if (err) reject(err);
        else resolve(port);
      });
    });
  });
}

export interface RwpServerHandle {
  readonly baseUrl: string;
  readonly port: number;
  readonly pid: number;
  pin: string;
  readonly dbPath: string;
  readonly mediaDir: string;
  regeneratePin(): Promise<string>;
  readRssKb(): number | null;
  stop(): Promise<void>;
}

export interface StartServerOptions {
  importSongsTxt?: boolean;
  importSongsJson?: boolean;
  importBible?: boolean;
  buildScheduleFromDb?: boolean;
}

export async function startRwpServer(options: StartServerOptions = {}): Promise<RwpServerHandle> {
  const {
    importSongsTxt = true,
    importSongsJson = true,
    importBible = true,
    buildScheduleFromDb = true,
  } = options;

  const binary = resolveServerBinary();
  const staticDir = path.join(REPO_ROOT, "dist");
  if (!fs.existsSync(path.join(staticDir, "index.html"))) {
    throw new Error(`dist/index.html not found at ${staticDir}. Run npm run build first.`);
  }

  const tmpDir = fs.mkdtempSync(path.join(os.tmpdir(), "rwp-e2e-"));
  const dbPath = path.join(tmpDir, "worship.db");
  const mediaDir = path.join(tmpDir, "media");
  fs.mkdirSync(mediaDir, { recursive: true });

  const requestedPort = await allocateFreePort();
  const args: string[] = [
    "--db",
    dbPath,
    "--media-dir",
    mediaDir,
    "--static-dir",
    staticDir,
    "--port",
    String(requestedPort),
  ];

  if (importSongsTxt) {
    args.push("--import-songs", path.join(REPO_ROOT, "samples", "songs_sample.txt"));
  }
  if (importSongsJson) {
    args.push("--import-songs", path.join(REPO_ROOT, "samples", "songs_sample.json"));
  }
  if (importBible) {
    args.push("--import-bible", path.join(REPO_ROOT, "samples", "bible_tb_sample.json"));
  }
  if (buildScheduleFromDb) {
    args.push("--build-schedule-from-db");
  }

  const child: ChildProcessWithoutNullStreams = spawn(binary, args, {
    cwd: REPO_ROOT,
    stdio: ["pipe", "pipe", "pipe"],
    env: {
      ...process.env,
      RUST_LOG: process.env.RUST_LOG ?? "warn",
    },
  });

  const stderrLines: string[] = [];
  child.stderr.setEncoding("utf8");
  child.stderr.on("data", (chunk: string) => {
    stderrLines.push(chunk);
  });

  const lineWaiters: Array<(line: string) => void> = [];
  const rl = readline.createInterface({ input: child.stdout });
  const bufferedLines: string[] = [];

  rl.on("line", (line) => {
    const trimmed = line.trim();
    if (!trimmed) return;
    const waiter = lineWaiters.shift();
    if (waiter) {
      waiter(trimmed);
    } else {
      bufferedLines.push(trimmed);
    }
  });

  function nextJsonLine<T extends Record<string, unknown>>(
    predicate: (obj: Record<string, unknown>) => boolean,
    timeoutMs = 15_000
  ): Promise<T> {
    return new Promise((resolve, reject) => {
      const timer = setTimeout(() => {
        reject(
          new Error(
            `Timed out waiting for rwp_server JSON output after ${timeoutMs}ms.\nstderr:\n${stderrLines.join("")}`
          )
        );
      }, timeoutMs);

      const onExit = (code: number | null, signal: NodeJS.Signals | null) => {
        clearTimeout(timer);
        reject(
          new Error(
            `rwp_server exited prematurely (code=${code}, signal=${signal}).\nstderr:\n${stderrLines.join("")}`
          )
        );
      };
      child.once("exit", onExit);

      const handleLine = (line: string) => {
        try {
          const parsed = JSON.parse(line) as Record<string, unknown>;
          if (predicate(parsed)) {
            clearTimeout(timer);
            child.off("exit", onExit);
            resolve(parsed as T);
            return;
          }
        } catch {
          // Ignore non-JSON log lines on stdout
        }
        waitForNext();
      };

      const waitForNext = () => {
        const queued = bufferedLines.shift();
        if (queued !== undefined) {
          handleLine(queued);
        } else {
          lineWaiters.push(handleLine);
        }
      };

      waitForNext();
    });
  }

  const readyMsg = await nextJsonLine<{ ready: boolean; port: number; pin: string }>(
    (obj) => obj.ready === true && typeof obj.port === "number" && typeof obj.pin === "string"
  );

  let currentPin = readyMsg.pin;
  const boundPort = readyMsg.port;
  const baseUrl = `http://127.0.0.1:${boundPort}`;
  const pid = child.pid ?? 0;

  return {
    baseUrl,
    port: boundPort,
    pid,
    get pin() {
      return currentPin;
    },
    set pin(v: string) {
      currentPin = v;
    },
    dbPath,
    mediaDir,
    async regeneratePin(): Promise<string> {
      const waitPromise = nextJsonLine<{ event: string; pin: string }>(
        (obj) => obj.event === "pin_regenerated" && typeof obj.pin === "string"
      );
      child.stdin.write("regenerate-pin\n");
      const resp = await waitPromise;
      currentPin = resp.pin;
      return resp.pin;
    },
    readRssKb(): number | null {
      if (!pid) return null;
      try {
        const status = fs.readFileSync(`/proc/${pid}/status`, "utf8");
        const match = status.match(/^VmRSS:\s+(\d+)\s+kB/m);
        return match ? Number(match[1]) : null;
      } catch {
        return null;
      }
    },
    async stop(): Promise<void> {
      rl.close();
      if (child.exitCode === null && !child.killed) {
        await new Promise<void>((resolve) => {
          const killTimer = setTimeout(() => {
            child.kill("SIGKILL");
          }, 3000);
          child.once("exit", () => {
            clearTimeout(killTimer);
            resolve();
          });
          child.kill("SIGTERM");
        });
      }
      try {
        fs.rmSync(tmpDir, { recursive: true, force: true });
      } catch {
        // Ignore cleanup errors
      }
    },
  };
}

export interface ErrorCollector {
  readonly errors: string[];
  assertClean(): void;
}

export function attachErrorCollector(page: Page, surfaceName: string): ErrorCollector {
  const errors: string[] = [];
  page.on("pageerror", (err) => {
    errors.push(`[${surfaceName} pageerror] ${err.message}`);
  });
  page.on("console", (msg) => {
    if (msg.type() === "error") {
      errors.push(`[${surfaceName} console.error] ${msg.text()}`);
    }
  });
  return {
    errors,
    assertClean() {
      expect(errors, `Unexpected runtime errors on ${surfaceName}`).toEqual([]);
    },
  };
}

export async function fillPinDigits(page: Page, pin: string): Promise<void> {
  expect(pin).toMatch(/^\d{4}$/);
  for (let i = 0; i < 4; i++) {
    const input = page.getByTestId(`pin-digit-${i}`);
    await expect(input).toBeVisible();
    await input.fill(pin[i]);
    await expect(input).toHaveValue(pin[i]);
  }
  await expect(page.getByTestId("pin-submit")).toBeEnabled();
}

export async function enterPinAndSubmit(page: Page, pin: string): Promise<void> {
  await fillPinDigits(page, pin);
  await page.getByTestId("pin-submit").click();
}

export async function submitPinAndWaitForAuthResponse(page: Page, pin: string): Promise<Response> {
  await fillPinDigits(page, pin);
  const [response] = await Promise.all([
    page.waitForResponse((r) => r.url().includes("/api/remote/auth")),
    page.getByTestId("pin-submit").click(),
  ]);
  return response;
}

export async function loginRemote(page: Page, baseUrl: string, pin: string): Promise<void> {
  await page.goto(`${baseUrl}/remote`, { waitUntil: "domcontentloaded" });
  await expect(page.getByTestId("remote-login-screen")).toBeVisible();
  await enterPinAndSubmit(page, pin);
  await expect(page.getByTestId("remote-btn-next")).toBeVisible();
  await expect(page.getByTestId("connection-pill")).toHaveAttribute("data-status", "connected");
}
