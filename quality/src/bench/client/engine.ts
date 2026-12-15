// The browsers of the client metrics: Playwright of the measured tree, Chromium or WebKit, headless, on their own CPUs.
import { homedir } from "node:os";
import { join } from "node:path";

export type BrowserName = "chromium" | "webkit";

/** Cores of the browser, apart from the cores of the hub (`0-1,12-13`), so that the two do not share a core. */
export const BROWSER_CPUS = "2-3,14-15";
export const HUB_CPUS = "0-1,12-13";

/** WebKit of Playwright needs ICU 74 and libxml2 2.9 that Arch lacks: the user-level copy of lane R2. */
const WEBKIT_ROOT = join(homedir(), "anima-perf-run", "lanes", "workspace", "r2-scratch");
const WEBKIT_RUNNER = process.env["ANIMA_BENCH_WEBKIT"] ?? join(WEBKIT_ROOT, "webkit-user", "pw_run.sh");
const WEBKIT_LIBS = process.env["ANIMA_BENCH_WEBKIT_LIBS"] ?? join(WEBKIT_ROOT, "ubuntu-libs", "root", "usr", "lib", "x86_64-linux-gnu");

/** The part of Playwright that the metrics use. The measured tree owns the package; the harness has no dependency on it. */
export interface Response {
  url(): string;
  status(): number;
  request(): Request;
  body(): Promise<Buffer>;
}
export interface Request {
  url(): string;
  method(): string;
  postData(): string | null;
  resourceType(): string;
}
export interface WebSocketLike {
  url(): string;
  on(event: "framereceived" | "framesent", listener: (frame: { payload: string | Buffer }) => void): void;
}
export interface Page {
  goto(url: string, options?: { waitUntil?: "commit" | "load" | "domcontentloaded" | "networkidle" }): Promise<unknown>;
  evaluate<T = unknown>(script: string): Promise<T>;
  waitForLoadState(state: "networkidle" | "load"): Promise<void>;
  click(selector: string): Promise<void>;
  on(event: "response", listener: (response: Response) => void): void;
  on(event: "websocket", listener: (socket: WebSocketLike) => void): void;
  close(): Promise<void>;
}
export interface BrowserContext {
  addCookies(cookies: Record<string, unknown>[]): Promise<void>;
  addInitScript(script: string): Promise<void>;
  newPage(): Promise<Page>;
  close(): Promise<void>;
}
export interface Browser {
  newContext(options: Record<string, unknown>): Promise<BrowserContext>;
  version(): string;
  close(): Promise<void>;
}
interface BrowserType {
  launch(options: Record<string, unknown>): Promise<Browser>;
}
interface PlaywrightModule {
  chromium: BrowserType;
  webkit: BrowserType;
}

export function browserOf(value: string | undefined): BrowserName {
  if (value === undefined || value === "chromium") return "chromium";
  if (value === "webkit") return "webkit";
  throw new Error(`bench: --browser must be chromium or webkit, not ${value}`);
}

/** Pin this process and the browsers that it starts afterwards (they inherit the affinity). */
export function pinToBrowserCpus(): void {
  Bun.spawnSync(["taskset", "-a", "-pc", BROWSER_CPUS, String(process.pid)], { stdout: "ignore", stderr: "ignore" });
}

async function playwrightOf(tree: string): Promise<PlaywrightModule> {
  const path = Bun.resolveSync("@playwright/test", join(tree, "apps", "client"));
  return (await import(path)) as PlaywrightModule;
}

export async function launch(tree: string, name: BrowserName): Promise<Browser> {
  const playwright = await playwrightOf(tree);
  if (name === "chromium") return playwright.chromium.launch({ headless: true });
  process.env["LD_LIBRARY_PATH"] = `${WEBKIT_LIBS}:${process.env["LD_LIBRARY_PATH"] ?? ""}`;
  return playwright.webkit.launch({ headless: true, executablePath: WEBKIT_RUNNER });
}

export interface Signed {
  origin: string;
  cookie: string;
}

/**
 * A new context with an empty cache that holds the browser token as the cookie `__Host-anima` (browser.rs:19-22).
 * Chromium refuses it as `url` on http and takes it as `domain` + `path`; WebKit refuses the `__Host-` cookie on http
 * whatever the form, so WebKit runs on TLS (see `ClientOptions.tls`).
 */
export async function signedContext(browser: Browser, signed: Signed): Promise<BrowserContext> {
  const context = await browser.newContext({ viewport: { width: 1280, height: 800 }, ignoreHTTPSErrors: true });
  await context.addCookies([
    { name: "__Host-anima", value: signed.cookie, domain: new URL(signed.origin).hostname, path: "/", secure: true, httpOnly: true, sameSite: "Strict" },
  ]);
  return context;
}
