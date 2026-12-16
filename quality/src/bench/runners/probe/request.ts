import { request, type IncomingMessage } from "node:http";
import { Stream } from "./stream.ts";

export interface Endpoint { port: number; key?: string; modelId: string }
type Mode = "probe" | "answer" | "tool" | "cancel";
interface Trial { prompt: string; limit: number; mode: Mode }

const tool = {
  type: "function",
  function: {
    name: "record_number",
    description: "Record one integer.",
    parameters: {
      type: "object", properties: { value: { type: "integer" } }, required: ["value"], additionalProperties: false,
    },
  },
};

function encode(endpoint: Endpoint, trial: Trial) {
  if (!endpoint.modelId.trim()) {
    throw new Error("Invalid local endpoint");
  }
  if (!trial.prompt.trim() || !Number.isSafeInteger(trial.limit) || trial.limit < 1 || trial.limit > 32768) {
    throw new Error("Invalid probe");
  }
  const body = JSON.stringify({
    model: endpoint.modelId,
    messages: [{ role: "user", content: trial.prompt }],
    temperature: 0,
    max_tokens: trial.limit,
    stream: true,
    stream_options: { include_usage: true },
    chat_template_kwargs: { enable_thinking: false },
    ...(trial.mode === "tool" ? { tools: [tool], tool_choice: "required" } : {}),
  });
  if (Buffer.byteLength(body) > 1024 * 1024) throw new Error("Large request");
  return body;
}

// A literal loopback host and one unpooled HTTP POST. This client never
// follows redirects or accepts an endpoint URL from benchmark configuration.
export function localPost<T>(
  endpoint: Endpoint,
  input: { body: string; accept: "text/event-stream" | "application/json" },
  signal: AbortSignal,
  read: (reply: IncomingMessage) => Promise<T>,
) {
  signal.throwIfAborted();
  if (!Number.isInteger(endpoint.port) || endpoint.port < 1 || endpoint.port > 65535) throw new Error("Invalid port");
  return new Promise<T>((resolve, reject) => {
    let reply: IncomingMessage | undefined;
    const post = request({
      method: "POST", host: "127.0.0.1", port: endpoint.port, path: "/v1/chat/completions",
      agent: false,
      headers: {
        ...(endpoint.key ? { Authorization: "Bearer " + endpoint.key } : {}),
        "Content-Length": Buffer.byteLength(input.body),
        "Content-Type": "application/json",
        Accept: input.accept,
        Connection: "close",
      },
    });
    // Bun may not emit an error when a request is interrupted before its
    // first response. Settle the caller directly so supervision can stop it.
    const abort = () => {
      reject(new Error("Request interrupted"));
      post.destroy();
      reply?.destroy();
    };
    const close = () => {
      signal.removeEventListener("abort", abort);
      reply?.destroy();
    };
    signal.addEventListener("abort", abort, { once: true });
    post.on("error", () => {
      reject(new Error("Local request failed"));
      close();
    });
    post.once("response", (response) => {
      reply = response;
      if (signal.aborted) close();
      else void read(response).then(resolve, reject).finally(close);
    });
    post.end(input.body);
  });
}

async function consume(reply: IncomingMessage, trial: Trial, start: number, signal: AbortSignal) {
  if (reply.statusCode !== 200 || reply.headers["content-type"]?.split(";")[0].trim().toLowerCase() !== "text/event-stream") {
    throw new Error("Expected a successful event stream");
  }
  const decoder = new TextDecoder("utf-8", { fatal: true });
  const stream = new Stream();
  let size = 0;
  for await (const chunk of reply) {
    signal.throwIfAborted();
    if (!(chunk instanceof Uint8Array)) throw new Error("Invalid body");
    size += chunk.byteLength;
    if (size > 8 * 1024 * 1024) throw new Error("Large body");
    stream.push(decoder.decode(chunk, { stream: true }), performance.now() - start);
    if (trial.mode === "cancel" && stream.interruptible() && !reply.complete) {
      reply.destroy();
      return { stream, totalMs: performance.now() - start };
    }
  }
  signal.throwIfAborted();
  const totalMs = performance.now() - start;
  stream.push(decoder.decode(), totalMs);
  stream.end(totalMs);
  return { stream, totalMs };
}

export async function generate(endpoint: Endpoint, trial: Trial, parent: AbortSignal) {
  const deadline = trial.mode === "probe" ? 900_000 : 45_000;
  const signal = AbortSignal.any([parent, AbortSignal.timeout(deadline)]);
  const body = encode(endpoint, trial);
  signal.throwIfAborted();
  const start = performance.now();
  return localPost(endpoint, { body, accept: "text/event-stream" }, signal,
    (reply) => consume(reply, trial, start, signal));
}
