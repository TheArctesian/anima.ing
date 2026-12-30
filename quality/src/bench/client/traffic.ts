// What a screen sends: each HTTP exchange and each WebSocket frame of the page, counted by operation (the counts are pure).
import type { Page, Response } from "./engine.ts";

export interface Exchange {
  url: string;
  status: number;
  /** The GraphQL operation name, or `null` for a request that is not a GraphQL POST. */
  operation: string | null;
  /** Bytes of the decoded body. */
  bytes: number;
}

export interface SocketTotals {
  framesIn: number;
  bytesIn: number;
  framesOut: number;
  bytesOut: number;
}

export interface Traffic {
  exchanges: Exchange[];
  socket: SocketTotals;
  /** Wait for each body that is still being read. */
  settle(): Promise<void>;
  /** Forget what was seen so far (a screen opens after the page booted). */
  reset(): void;
}

const OPERATION = /\b(?:query|mutation|subscription)\s+(\w+)/;

/** The operation name of the body of a GraphQL POST. */
export function operationOf(postData: string | null): string | null {
  if (postData === null) return null;
  try {
    const body = JSON.parse(postData) as { operationName?: unknown; query?: unknown };
    if (typeof body.operationName === "string") return body.operationName;
    if (typeof body.query === "string") return OPERATION.exec(body.query)?.[1] ?? "anonymous";
  } catch {
    return null;
  }
  return null;
}

async function exchangeOf(response: Response, readBody: boolean): Promise<Exchange> {
  const request = response.request();
  const bytes = readBody ? await response.body().then((body) => body.length, () => 0) : 0;
  const operation = request.method() === "POST" ? operationOf(request.postData()) : null;
  return { url: new URL(response.url()).pathname, status: response.status(), operation, bytes };
}

/** Without `readBodies` each exchange has 0 bytes. */
export function watchTraffic(page: Page, readBodies = true): Traffic {
  const pending: Promise<void>[] = [];
  const traffic: Traffic = {
    exchanges: [],
    socket: { framesIn: 0, bytesIn: 0, framesOut: 0, bytesOut: 0 },
    settle: async () => {
      await Promise.all(pending);
    },
    reset: () => {
      traffic.exchanges.length = 0;
      traffic.socket = { framesIn: 0, bytesIn: 0, framesOut: 0, bytesOut: 0 };
    },
  };
  page.on("response", (response) => {
    pending.push(exchangeOf(response, readBodies).then((exchange) => void traffic.exchanges.push(exchange)));
  });
  page.on("websocket", (socket) => {
    socket.on("framereceived", ({ payload }) => {
      traffic.socket.framesIn++;
      traffic.socket.bytesIn += Buffer.byteLength(payload);
    });
    socket.on("framesent", ({ payload }) => {
      traffic.socket.framesOut++;
      traffic.socket.bytesOut += Buffer.byteLength(payload);
    });
  });
  return traffic;
}

/** The numbers of one screen: requests and bytes in all, by GraphQL operation, and the socket. */
export function countsOf(exchanges: Exchange[], socket: SocketTotals): Record<string, number> {
  const counts: Record<string, number> = { requests: exchanges.length, bytes: 0, graphql_requests: 0, graphql_bytes: 0, static_requests: 0, static_bytes: 0 };
  for (const exchange of exchanges) {
    counts["bytes"] = (counts["bytes"] ?? 0) + exchange.bytes;
    const kind = exchange.operation === null ? "static" : "graphql";
    counts[`${kind}_requests`] = (counts[`${kind}_requests`] ?? 0) + 1;
    counts[`${kind}_bytes`] = (counts[`${kind}_bytes`] ?? 0) + exchange.bytes;
    if (exchange.operation !== null) {
      counts[`op_${exchange.operation}_n`] = (counts[`op_${exchange.operation}_n`] ?? 0) + 1;
      counts[`op_${exchange.operation}_bytes`] = (counts[`op_${exchange.operation}_bytes`] ?? 0) + exchange.bytes;
    }
  }
  return { ...counts, socket_frames_in: socket.framesIn, socket_bytes_in: socket.bytesIn, socket_frames_out: socket.framesOut, socket_bytes_out: socket.bytesOut };
}
