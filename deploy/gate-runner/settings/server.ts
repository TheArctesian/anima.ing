import { randomBytes } from "node:crypto";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { openAccount, record, type Session } from "../live/access.ts";
import { readMachines } from "../pilot/inventory.ts";
import { available, type Account, type Host } from "../pilot/placement.ts";

function reason(host: Host, account: Account) {
  if (account.excluded.has(host.id)) return "Excluded from builds";
  if (!account.enabled) return "Account builds are off";
  if (host.status !== "UP") return "Offline";
  if (host.maintenance) return "In maintenance";
  if (host.metricsStale) return "Waiting for fresh device metrics";
  return available(host, account) ? "Eligible when a disposable worker is ready" : "Work disabled or on hold";
}

export function settings(session: Session, request: unknown, hosts: Host[]) {
  session.check();
  if (!record(request)) throw new Error("Invalid change");
  if (Object.keys(request).length) {
    if (typeof request.enabled !== "boolean" || typeof request.id !== "string") throw new Error("Invalid switch");
    if (request.id === "account") session.store.setEnabled(request.enabled);
    else if (hosts.some(h => h.id === request.id)) session.store.exclude(request.id, !request.enabled);
    else throw new Error("Unknown host");
  }
  const account = session.store.account();
  return { enabled: account.enabled, hosts: hosts.map(h => ({
    id: h.id, name: h.name ?? "Mac", included: !account.excluded.has(h.id), reason: reason(h, account),
  })) };
}

export function serve(session: Session, machines = readMachines) {
  const token = randomBytes(32).toString("hex");
  const base = "http://127.0.0.1:";
  const server = Bun.serve({ hostname: "127.0.0.1", port: 0, maxRequestBodySize: 2048,
    async fetch(req, listener) {
      const url = new URL(req.url);
      const origin = base + String(listener.port);
      const headers = { "Cache-Control": "no-store", "Referrer-Policy": "no-referrer",
        "Content-Security-Policy": "default-src 'none'; script-src 'self'; style-src 'unsafe-inline'; connect-src 'self'; frame-ancestors 'none'; base-uri 'none'" };
      if (url.origin !== origin || req.headers.get("host") !== new URL(origin).host) return new Response(null, { status: 403 });
      if (req.method === "GET" && ["/", "/settings.js"].includes(url.pathname)) {
        const page = url.pathname === "/";
        return new Response(readFileSync(join(import.meta.dir, page ? "page.html" : "settings.js")),
          { headers: { ...headers, "Content-Type": page ? "text/html; charset=utf-8" : "text/javascript" } });
      }
      if (req.method !== "POST" || url.pathname !== "/account" || req.headers.get("origin") !== origin
        || req.headers.get("x-session") !== token) return new Response(null, { status: 403 });
      try {
        const change: unknown = await req.json();
        session.check();
        const hosts = machines();
        if (!hosts) throw new Error("No inventory");
        return Response.json(settings(session, change, hosts), { headers });
      } catch { return new Response(null, { status: 409 }); }
    },
  });
  return { url: base + String(server.port) + "/#" + token, stop: () => server.stop(true) };
}

if (import.meta.main) {
  const session = openAccount("preview");
  const ui = serve(session);
  Bun.spawnSync(["open", ui.url]);
  console.log("Builder settings open locally. Stop this process to close access.");
}
