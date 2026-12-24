// One hub that serves the client build, one browser token for it, and the options that each metric of the client reads.
import { randomBytes, createHash } from "node:crypto";
import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { numberOf, valueOf } from "../arguments.ts";
import { HUB_CPUS, browserOf, signedContext, type Browser, type BrowserContext, type BrowserName, type Page, type Signed } from "./engine.ts";
import { seedsOf } from "../hub/seeds/seed.ts";
import { startHub, stopHub, type HubSession } from "../hub/session.ts";
import { psql, removeClone } from "../postgres.ts";
import { record, type RunRecord } from "../run-record.ts";
import { summarise } from "../samples.ts";
import { commitOf } from "../count/tree.ts";
import { watchTraffic, type Traffic } from "./traffic.ts";
import { install } from "./watch.ts";

export interface ClientOptions {
  tree: string;
  browser: BrowserName;
  fleet: string;
  runs: number;
  samples: number;
  port: number;
  /** The hub serves https with a self-signed certificate: needed for WebKit, which keeps no `__Host-` cookie on http. */
  tls: boolean;
  /** `--clone`: a copy-on-write clone of the fleet cluster (see `openFleet`). */
  clone: boolean;
  /** `--seed a,b`: extra rows for the run database. */
  seeds: string[];
  /** `--settle-ms`: how long the start-up jobs of the hub get before the first page. */
  settleMs: number;
  /** The port that the pages use, when it is not that of the hub: the metric forwards it. */
  publicPort?: number;
}

/** The hub asks a public server for the tiles of the map: a proxy that refuses each connection keeps the run on this machine. */
const NO_WAY_OUT = { HTTPS_PROXY: "http://127.0.0.1:9", HTTP_PROXY: "http://127.0.0.1:9", NO_PROXY: "127.0.0.1" };

/** Each client metric has its own port in the range 18450-18459 of the client area. */
export function clientOptions(root: string, args: string[], port: number): ClientOptions {
  return {
    tree: valueOf(args, "--tree") ?? root,
    browser: browserOf(valueOf(args, "--browser")),
    fleet: valueOf(args, "--fleet") ?? "fleet_1000",
    runs: numberOf(args, "--runs", 5),
    samples: numberOf(args, "--samples", 5),
    port: numberOf(args, "--port", port),
    tls: (valueOf(args, "--tls") ?? (valueOf(args, "--browser") === "webkit" ? "on" : "off")) === "on",
    clone: args.includes("--clone"),
    seeds: seedsOf(valueOf(args, "--seed")),
    settleMs: numberOf(args, "--settle-ms", 0),
  };
}

export interface Stack {
  hub: HubSession;
  signed: Signed;
  /** The folder of the certificate, when the hub serves https. */
  certificates?: string;
  /** Leaves no hub and no clone behind when a signal ends the harness. */
  killOnExit: () => void;
}

/** A certificate and key for 127.0.0.1, valid two days. The harness trusts it for its own requests (loopback only). */
function selfSigned(): { folder: string; cert: string; key: string } {
  const folder = mkdtempSync(join(tmpdir(), "anima-bench-tls-"));
  const cert = join(folder, "cert.pem");
  const key = join(folder, "key.pem");
  const made = Bun.spawnSync(["openssl", "req", "-x509", "-newkey", "ec", "-pkeyopt", "ec_paramgen_curve:prime256v1", "-nodes", "-days", "2", "-subj", "/CN=127.0.0.1",
    "-addext", "subjectAltName=IP:127.0.0.1", "-keyout", key, "-out", cert], { stdout: "ignore", stderr: "pipe" });
  if (made.exitCode !== 0) throw new Error(`bench: openssl failed: ${made.stderr.toString()}`);
  return { folder, cert, key };
}

/** A browser token as the hub writes it for a sign-in from a browser: kind `browser`, SHA-256 of 32 random bytes (tokens.rs:76-104). */
function insertBrowserToken(hub: HubSession): string {
  const raw = randomBytes(32);
  const hash = createHash("sha256").update(raw).digest("hex");
  psql(hub.server, hub.database, `INSERT INTO access.api_tokens (id, operator_id, token_hash, kind, scope, expires_at, created_at)
    SELECT gen_random_uuid(), id, decode('${hash}', 'hex'), 'browser', 'write', now() + interval '1 day', now() FROM access.operators;`);
  return raw.toString("base64url");
}

async function waitForHealth(hub: HubSession): Promise<void> {
  for (let attempt = 0; attempt < 600; attempt++) {
    if (hub.process.exitCode !== null) throw new Error(`bench: the hub stopped with exit ${hub.process.exitCode}; see ${hub.hubLog}`);
    try {
      if ((await fetch(`${hub.origin}/health`)).ok) return;
    } catch {
      // The hub has not bound its port yet.
    }
    await Bun.sleep(25);
  }
  throw new Error(`bench: the hub did not answer /health in 15 s; see ${hub.hubLog}`);
}

/** The hub of the tree on a copy of the fleet; it serves `apps/client/build` and takes its own origin as the public origin. */
export async function startStack(options: ClientOptions): Promise<Stack> {
  const originAt = (port: number): string => `${options.tls ? "https" : "http"}://127.0.0.1:${port}`;
  const origin = originAt(options.publicPort ?? options.port);
  const tls = options.tls ? selfSigned() : undefined;
  if (tls !== undefined) process.env["NODE_TLS_REJECT_UNAUTHORIZED"] = "0";
  const started = startHub({
    tree: options.tree,
    fleet: options.fleet,
    port: options.port,
    cpus: process.platform === "linux" ? HUB_CPUS : "",
    clone: options.clone,
    seeds: options.seeds,
    env: {
      ...NO_WAY_OUT,
      ANIMA_WEB_ROOT: join(options.tree, "apps", "client", "build"),
      ANIMA_PUBLIC_ORIGIN: origin,
      ...(tls === undefined ? {} : { ANIMA_TLS_CERT_FILE: tls.cert, ANIMA_TLS_KEY_FILE: tls.key }),
    },
  });
  const hub = { ...started, origin: originAt(options.port) };
  const killOnExit = (): void => {
    hub.process.kill("SIGKILL");
    if (hub.clone) removeClone(hub.server);
  };
  process.once("exit", killOnExit);
  await waitForHealth(hub);
  await Bun.sleep(options.settleMs);
  return { hub, signed: { origin, cookie: insertBrowserToken(hub) }, killOnExit, ...(tls === undefined ? {} : { certificates: tls.folder }) };
}

export async function stopStack(stack: Stack): Promise<void> {
  process.off("exit", stack.killOnExit);
  await stopHub(stack.hub);
  if (stack.certificates !== undefined) rmSync(stack.certificates, { recursive: true, force: true });
}

export interface Measured {
  metric: string;
  unit: string;
  clock: RunRecord["clock"];
  samples: number[];
  counts?: Record<string, number | string>;
  notes?: string[];
}

/** One record file for one run of a metric; the metric id carries the browser. */
export function write(options: ClientOptions, measured: Measured): string {
  const path = record({ ...measured, metric: `${measured.metric}-${options.browser}`, commit: commitOf(options.tree, "HEAD") });
  console.log(`bench: ${path}`);
  return path;
}

/** The METRIC lines of one run: the median of the samples in ms, and the counts of the last sample. */
export function print(name: string, samples: number[], counts: Record<string, number> = {}): void {
  console.log(`METRIC ${name} ${summarise(samples).median.toFixed(3)} ms`);
  for (const [count, value] of Object.entries(counts)) console.log(`METRIC ${name}.${count} ${value} ${count.endsWith("_ms") ? "ms" : count.includes("bytes") ? "B" : "count"}`);
}

export interface Visit {
  context: BrowserContext;
  page: Page;
  traffic: Traffic;
}

/** A new context with an empty cache, signed in, with the watchers installed; `firstSelector` is armed before the page's own scripts. */
export function freshVisit(browser: Browser, signed: Signed, firstSelector?: string): Promise<Visit> {
  return visit(browser, signed, firstSelector === undefined ? {} : { firstSelector });
}

export interface VisitOptions {
  firstSelector?: string;
  /** A script of the metric that runs before those of the page. */
  script?: string;
  /** Count without the bodies: to read 9 MB back through the protocol takes the browser's time, so a timed visit does not. */
  timed?: boolean;
  /** The phone layout. */
  phone?: boolean;
}

export async function visit(browser: Browser, signed: Signed, { firstSelector, script, timed = false, phone = false }: VisitOptions): Promise<Visit> {
  const context = await signedContext(browser, signed, phone);
  if (script !== undefined) await context.addInitScript(script);
  await install(context, firstSelector);
  const page = await context.newPage();
  return { context, page, traffic: watchTraffic(page, !timed) };
}
