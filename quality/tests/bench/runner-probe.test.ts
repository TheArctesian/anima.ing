import { expect, test } from "bun:test";
import { probe, qualify, type Endpoint } from "../../src/bench/runners/probe.ts";

const done = "data: [DONE]\r\n\r\n";
const event = (packet: unknown) => "data: " + JSON.stringify(packet) + "\r\n\r\n";
const delta = (content: string) => event({ choices: [{ delta: { content } }] });
const count = (n: number) => event({ choices: [], usage: { completion_tokens: n } });
const answer = (n: string) => delta(n) + count(1) + done;
const signal = () => AbortSignal.timeout(3000);
const headers = { "Content-Type": "text/event-stream; charset=utf-8" };

function stream(...chunks: string[]) {
  return new Response(chunks.join(""), { headers });
}

async function fixture(reply: (request: Request) => Promise<Response> | Response, trial: (ep: Endpoint) => Promise<void>) {
  const server = Bun.serve({ hostname: "127.0.0.1", port: 0, fetch: reply });
  try {
    if (!server.port) throw new Error("Missing loopback test port");
    await trial({ port: server.port, modelId: "fixture", key: "private-fixture" });
  } finally {
    await server.stop(true);
  }
}

function delayed(first: string, rest: string, ms: number) {
  let timer: ReturnType<typeof setTimeout>;
  return new Response(new ReadableStream<Uint8Array>({
    start(controller) {
      controller.enqueue(Buffer.from(first));
      timer = setTimeout(() => {
        controller.enqueue(Buffer.from(rest));
        controller.close();
      }, ms);
    },
    cancel() { clearTimeout(timer); },
  }), { headers });
}

test("RustingStrata final chunk timing and usage, fragmented UTF-8 and multi-line SSE", async () => {
  let sent = false;
  await fixture(async (req) => {
    const body = await req.text();
    sent = req.method === "POST" && new URL(req.url).pathname === "/v1/chat/completions"
      && req.headers.get("authorization") === "Bearer private-fixture"
      && req.headers.get("content-length") === String(Buffer.byteLength(body));
    expect(JSON.parse(body)).toMatchObject({
      model: "fixture", messages: [{ role: "user", content: "synthetic ☂" }],
      stream_options: { include_usage: true }, chat_template_kwargs: { enable_thinking: false },
      temperature: 0, stream: true, max_tokens: 8,
    });
    const bytes = Buffer.from(delta("☂"));
    const split = bytes.indexOf("☂") + 1;
    return new Response(new ReadableStream<Uint8Array>({
      async start(controller) {
        controller.enqueue(Buffer.from(": ping\r\n\r\ndata: {\"choices\":\r\ndata: [{\"delta\":{\"role\":\"assistant\"}}]}\r\n\r\n"));
        controller.enqueue(bytes.subarray(0, split));
        await Bun.sleep(10);
        controller.enqueue(bytes.subarray(split));
        controller.enqueue(Buffer.from(delta(" rain") + event({
          choices: [{ delta: {}, finish_reason: "stop" }],
          usage: { prompt_tokens: 6, completion_tokens: 4, total_tokens: 10 },
          timings: { predicted_n: 4, predicted_ms: 4 },
        }) + done.trim()));
        controller.close();
      },
    }), { headers });
  }, async (ep) => {
    const output = await probe(ep, "synthetic ☂", 8, signal());
    expect(sent).toBe(true);
    expect(output).toMatchObject({ tokens: 4, text: "☂ rain", tokensPerSecond: 1000 });
    expect(output.firstMs).toBeGreaterThan(0);
    expect(output.totalMs).toBeGreaterThanOrEqual(output.firstMs);
  });
});

test("the first visible answer starts the clock, separate OpenAI usage counts generated tokens", async () => {
  const reasoning = event({ choices: [{ delta: { reasoning_content: "hidden" } }] });
  await fixture(() => delayed(reasoning, delta("four") + count(1) + done, 30), async (ep) => {
    const output = await probe(ep, "fixture", 8, signal());
    expect(output.text).toBe("four");
    expect(output.tokens).toBe(1);
    expect(output.tokensPerSecond).toBeGreaterThan(0);
    expect(output.firstMs).toBeGreaterThanOrEqual(20);
  });
});

test("rejects incomplete, empty, failed and contradictory generations without leaking content", async () => {
  const text = delta("private-answer");
  const bad = [
    text + count(1), count(1) + done, delta(" ") + count(1) + done, text + done,
    text + count(4) + done, text + count(-1) + done, text + count(1.25) + done,
    text + count(1) + count(2) + done, text + count(1) + done + done,
    text + event({ usage: { completion_tokens: 1, prompt_tokens: 3, total_tokens: 5 } }) + done,
    text + event({ usage: { completion_tokens: 1 }, timings: { predicted_n: 2, predicted_ms: 5 } }) + done,
    text + event({ error: "private-answer" }) + count(1) + done, "data: private-answer\n\n" + done,
    text + event({ choices: [{ finish_reason: "error" }] }) + count(1) + done,
  ];
  let n = 0;
  await fixture(() => stream(bad[n++]), async (ep) => {
    for (const ignored of bad) {
      await expect(probe(ep, ignored, 3, signal())).rejects.toThrow(/^Local runner probe failed$/u);
    }
    expect(n).toBe(bad.length);
  });
});

test("does not forward requests or headers across redirects and does not interpret HTTP errors as text", async () => {
  let n = 0;
  await fixture((req) => {
    n++;
    if (n === 1) return Response.redirect(new URL("/second", req.url).href, 307);
    if (n === 2) return new Response(answer("5"), { status: 500, headers });
    return new Response(answer("5"));
  }, async (ep) => {
    for (let i = 0; i < 3; i++) await expect(probe(ep, "fixture", 2, signal())).rejects.toThrow();
    expect(n).toBe(3);
  });
});

test("an interrupted body and parent cancellation do not become a successful probe", async () => {
  const stop = new AbortController();
  await fixture(() => {
    setTimeout(() => { stop.abort("private-reason"); }, 20);
    return delayed(delta("first"), count(1) + done, 500);
  }, async (ep) => {
    await expect(probe(ep, "fixture", 1, stop.signal)).rejects.toThrow(/^Local runner probe interrupted$/u);
    await expect(qualify(ep, stop.signal)).rejects.toThrow(/^Local runner qualification interrupted$/u);
  });
});

function call() {
  const start = { index: 0, id: "call_1", type: "function", function: { name: "record_number", arguments: "" } };
  const tool = (entry: unknown) => event({ choices: [{ delta: { tool_calls: [entry] } }] });
  return stream(tool(start), tool({ index: 0, function: { arguments: '{"value":' } }),
    tool({ index: 0, function: { arguments: "7}" } }), event({ choices: [{ finish_reason: "tool_calls" }] }), done);
}

test("qualifies exact answers, streamed tool-call fragments, interruption with follow-up and concurrent clients", async () => {
  let followup = false;
  let waiting = 0;
  let peak = 0;
  await fixture(async (req) => {
    const body = await req.text();
    if (body.includes("record_number")) return call();
    if (body.includes("consecutive integers")) return delayed(delta("100"), count(1) + done, 500);
    if (body.includes("2 + 3")) return stream(answer("5"));
    if (body.includes("13 - 4")) return stream(answer("9"));
    if (body.includes("6 + 3")) {
      followup = true;
      return stream(answer("9"));
    }
    peak = Math.max(peak, ++waiting);
    await Bun.sleep(30);
    waiting--;
    return stream(answer(body.includes("7 + 4") ? "11" : "8"));
  }, async (ep) => {
    expect(await qualify(ep, signal())).toEqual({ correct: true, tools: true, cancel: true, parallel: true });
    expect(followup).toBe(true);
    expect(peak).toBe(2);
  });
});

test("a tool refusal, already finished generation or busy second client does not invalidate the other tests", async () => {
  await fixture(async (req) => {
    const body = await req.text();
    if (body.includes("record_number") || body.includes("7 + 4")) return new Response(null, { status: 503 });
    return stream(answer(body.includes("2 + 3") ? "5" : "9"));
  }, async (ep) => {
    expect(await qualify(ep, signal())).toEqual({ correct: true, tools: false, cancel: false, parallel: false });
  });
});

test("rejects a prose answer presenting a number or tool call as plain text", async () => {
  await fixture(() => stream(answer("The answer is 5. record_number(7)")), async (ep) => {
    expect(await qualify(ep, signal())).toEqual({ correct: false, tools: false, cancel: false, parallel: false });
  });
});
