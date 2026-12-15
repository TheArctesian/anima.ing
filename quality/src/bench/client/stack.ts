// One hub that serves the client build, one browser token for it, and the options that each metric of the client reads.
import { randomBytes, createHash } from "node:crypto";
import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { numberOf, valueOf } from "../arguments.ts";
import { HUB_CPUS, browserOf, signedContext, type Browser, type BrowserContext, type BrowserName, type Page, type Signed } from "./engine.ts";
import { startHub, stopHub, type HubSession } from "../hub/session.ts";
import { psql } from "../postgres.ts";
import { record, type RunRecord } from "../run-record.ts";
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
}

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
  };
}

export interface Stack {
  hub: HubSession;
  signed: Signed;
  /** The folder of the certificate, when the hub serves https. */
  certificates?: string;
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
  const origin = `${options.tls ? "https" : "http"}://127.0.0.1:${options.port}`;
  const tls = options.tls ? selfSigned() : undefined;
  if (tls !== undefined) process.env["NODE_TLS_REJECT_UNAUTHORIZED"] = "0";
  const started = startHub({
    tree: options.tree,
    fleet: options.fleet,
    port: options.port,
    cpus: HUB_CPUS,
    env: {
      ANIMA_WEB_ROOT: join(options.tree, "apps", "client", "build"),
      ANIMA_PUBLIC_ORIGIN: origin,
      ...(tls === undefined ? {} : { ANIMA_TLS_CERT_FILE: tls.cert, ANIMA_TLS_KEY_FILE: tls.key }),
    },
  });
  const hub = { ...started, origin };
  await waitForHealth(hub);
  return { hub, signed: { origin, cookie: insertBrowserToken(hub) }, certificates: tls?.folder };
}

export async function stopStack(stack: Stack): Promise<void> {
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

export interface Visit {
  context: BrowserContext;
  page: Page;
  traffic: Traffic;
}

/** A new context with an empty cache, signed in, with the watchers installed; `firstSelector` is armed before the page's own scripts. */
export async function freshVisit(browser: Browser, signed: Signed, firstSelector?: string): Promise<Visit> {
  const context = await signedContext(browser, signed);
  await install(context, firstSelector);
  const page = await context.newPage();
  return { context, page, traffic: watchTraffic(page) };
}
