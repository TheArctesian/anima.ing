// Fixed prompts only. Never write answer text or HTTP bodies to a report.
import { request, type IncomingMessage } from "node:http";
import { physical, type Disk, type Point, type Reads } from "./disk.ts";

interface Packet {
  choices?: { delta?: { content?: string; reasoning?: string; reasoning_content?: string } }[];
  usage?: { completion_tokens?: number; prompt_tokens?: number; prompt_tokens_details?: { cached_tokens?: number } };
  timings?: { predicted_ms?: number; predicted_n?: number; cache_n?: number };
  error?: unknown;
}

export interface Trial {
  model: string;
  tokens: number;
  port: number;
  wait: number;
  disk?: Disk;
}

export interface Sample {
  firstMs: number;
  totalMs: number;
  tokensPerSecond: number;
  timing: "native" | "stream";
  input: number | null;
  output: number;
  cached: number | null;
  reads: Reads | null;
}

export interface Result extends Sample {
  index: number;
  engine: string;
  peerLayers: number | null;
  copy: string;
  node: string;
}

function generated(packet: Packet) {
  const delta = packet.choices?.[0]?.delta;
  return Boolean(delta?.content || delta?.reasoning || delta?.reasoning_content);
}

function cached(packet?: Packet["usage"], timing?: Packet["timings"]) {
  return packet?.prompt_tokens_details?.cached_tokens ?? timing?.cache_n ?? null;
}

function nativeTime(timing: Packet["timings"], output: number, totalMs: number) {
  const ms = timing?.predicted_ms;
  return timing?.predicted_n === output && typeof ms === "number" && Number.isFinite(ms)
    && ms > 0 && ms <= totalMs + 1 ? ms : null;
}

export class Events {
  private first?: number;
  private last?: number;
  private complete = false;
  private usage?: Packet["usage"];
  private timing?: Packet["timings"];
  private points: Point[] = [];

  line(text: string, clock: number, disk?: Disk): void {
    if (!text.startsWith("data:")) return;
    const value = text.slice(5).trim();
    if (value === "[DONE]") {
      this.complete = true;
      return;
    }
    const packet = JSON.parse(value) as Packet;
    if (this.complete || packet.error) throw new Error("Invalid completion");
    this.usage = packet.usage ?? this.usage;
    this.timing = packet.timings ?? this.timing;
    if (!generated(packet)) return;
    this.first ??= clock;
    this.last = clock;
    if (disk) this.points.push({ clock, ...disk.read() });
  }

  finish(totalMs: number, output: number): Sample {
    const firstMs = this.first;
    const last = this.last;
    if (!this.complete || this.usage?.completion_tokens !== output || firstMs === undefined || last === undefined) {
      throw new Error("Incomplete stream or token count mismatch");
    }
    const ms = nativeTime(this.timing, output, totalMs);
    const rate = ms ? 1000 * output / ms : 1000 * (output - 1) / (last - firstMs);
    if (!Number.isFinite(rate) || rate <= 0) throw new Error("Insufficient timing");
    return {
      firstMs, totalMs, tokensPerSecond: rate, timing: ms ? "native" : "stream",
      input: this.usage.prompt_tokens ?? null, output,
      cached: cached(this.usage, this.timing),
      reads: physical(this.points),
    };
  }
}

function prompt(session: number, index: number): string {
  const n = session * 10000 + index;
  const passage = index % 2 === 0 ? "A fox walked around the quiet lake before dawn. ".repeat(90) : "";
  return "Example " + n + ". " + passage + "List 4000 consecutive integers beginning with " + (n + 11) + ". Include every number.";
}

async function read(reply: IncomingMessage, trial: Trial, start: number): Promise<Sample> {
  if (reply.statusCode !== 200) {
    console.error("Model address returned HTTP " + Number(reply.statusCode));
    throw new Error("Model request refused");
  }
  const events = new Events();
  let pending = "";
  let bytes = 0;
  reply.setEncoding("utf8");
  for await (const chunk of reply) {
    if (typeof chunk !== "string") throw new Error("Expected UTF-8");
    bytes += chunk.length;
    if (bytes > 16 * 1024 * 1024) throw new Error("Large stream");
    const lines = (pending + chunk).split("\n");
    pending = lines.pop() ?? "";
    const now = performance.now() - start;
    for (const line of lines) events.line(line, now, trial.disk);
  }
  events.line(pending, performance.now() - start, trial.disk);
  return events.finish(performance.now() - start, trial.tokens);
}

function identity(reply: IncomingMessage) {
  const field = (name: string) => String(reply.headers["anima-" + name] ?? "");
  const copy = field("copy");
  const node = field("node");
  const engine = field("engine");
  const layers = field("peer-layers");
  if (![copy, node].every((s) => /^[a-f0-9-]{36}$/iu.test(s)) || !["llama.cpp", "magnitude"].includes(engine)) {
    throw new Error("No verified model route");
  }
  if (layers && !/^\d{1,4}$/u.test(layers)) throw new Error("Bad layer count");
  return { copy, node, engine, peerLayers: layers ? Number(layers) : null };
}

export async function run(trial: Trial, session: number, index: number, signal: AbortSignal): Promise<Result> {
  const key = process.env.ANIMA_MODEL_KEY;
  if (!key) throw new Error("Supply ANIMA_MODEL_KEY privately");
  const body = JSON.stringify({
    model: trial.model, temperature: 0, max_tokens: trial.tokens, stream: true,
    stream_options: { include_usage: true }, cache_prompt: false, ignore_eos: true,
    messages: [{ role: "user", content: prompt(session, index) }],
  });
  const start = performance.now();
  const reply = await new Promise<IncomingMessage>((resolve, reject) => {
    const post = request({
      host: "127.0.0.1", port: trial.port, agent: false, method: "POST", path: "/v1/chat/completions",
      signal: AbortSignal.any([signal, AbortSignal.timeout((trial.wait + 900) * 1000)]),
      headers: {
        Authorization: "Bearer " + key, "Content-Type": "application/json", "Anima-Wait": String(trial.wait),
        "Content-Length": Buffer.byteLength(body), Connection: "close",
      },
    }, resolve);
    post.on("error", reject);
    post.end(body);
  });
  try {
    const sample = await read(reply, trial, start);
    return { index, ...identity(reply), ...sample };
  } finally {
    reply.destroy();
  }
}
