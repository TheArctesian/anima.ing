// Answers of a real hub recorded once, then served at once from a local stub, so that `anima` can be timed apart from the hub.

export interface Recorded {
  status: number;
  contentType: string;
  body: string;
}

/** An exact key (method, path, body) and a loose one (method, path, GraphQL document only) for a request that varies in its variables. */
export function requestKeys(method: string, path: string, body: string): [exact: string, loose: string] {
  let loose = `${method} ${path}`;
  try {
    const parsed = JSON.parse(body) as { query?: unknown };
    if (typeof parsed.query === "string") loose = `${method} ${path} ${parsed.query.replace(/\s+/g, " ").trim()}`;
  } catch {
    // not JSON: the loose key is the path alone
  }
  return [`${method} ${path} ${body}`, loose];
}

export interface Recording {
  recorded: Map<string, Recorded>;
  count: () => number;
  stop: () => void;
}

const FORWARDED_AWAY = new Set(["host", "content-length", "connection", "accept-encoding"]);

/** A proxy on `port` to the real hub that keeps each answer. */
export function startRecording(port: number, upstream: string): Recording {
  const recorded = new Map<string, Recorded>();
  let forwarded = 0;
  const server = Bun.serve({
    hostname: "127.0.0.1",
    port,
    async fetch(request) {
      const url = new URL(request.url);
      const path = url.pathname + url.search;
      const body = await request.text();
      const headers = new Headers([...request.headers].filter(([name]) => !FORWARDED_AWAY.has(name)));
      headers.set("accept-encoding", "identity");
      const answer = await fetch(upstream + path, { method: request.method, headers, body: body === "" ? undefined : body });
      const text = await answer.text();
      forwarded++;
      const entry = { status: answer.status, contentType: answer.headers.get("content-type") ?? "application/json", body: text };
      const [exact, loose] = requestKeys(request.method, path, body);
      recorded.set(exact, entry);
      if (!recorded.has(loose)) recorded.set(loose, entry);
      return new Response(text, { status: entry.status, headers: { "content-type": entry.contentType } });
    },
  });
  return { recorded, count: () => forwarded, stop: () => void server.stop(true) };
}

export interface Replay {
  served: () => number;
  misses: () => string[];
  stop: () => void;
}

/** A stub on `port` that answers each request from the recording, with no work. */
export function startReplay(port: number, recorded: Map<string, Recorded>): Replay {
  let served = 0;
  const missed: string[] = [];
  const server = Bun.serve({
    hostname: "127.0.0.1",
    port,
    async fetch(request) {
      const url = new URL(request.url);
      const path = url.pathname + url.search;
      const [exact, loose] = requestKeys(request.method, path, await request.text());
      const entry = recorded.get(exact) ?? recorded.get(loose);
      if (entry === undefined) {
        missed.push(`${request.method} ${path}`);
        return new Response("no recorded answer", { status: 599 });
      }
      served++;
      return new Response(entry.body, { status: entry.status, headers: { "content-type": entry.contentType } });
    },
  });
  return { served: () => served, misses: () => missed, stop: () => void server.stop(true) };
}
