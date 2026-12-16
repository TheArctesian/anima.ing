import { expect, test } from "bun:test";
import { review } from "../../../src/bench/runners/validation/answers.ts";

const labels = [
  "short-balance", "short-clock", "short-case", "short-order",
  "long-lookup", "long-balance", "long-route", "short-tool", "long-tool",
];
const expected = ["49", "22:23", "beta-31", "2,5,11,17", "LARCH", "132", "OAK"];

function reply(text: string) {
  const packet = { choices: [{ delta: { content: text } }], usage: { completion_tokens: 5 } };
  return new Response("data: " + JSON.stringify(packet) + "\n\ndata: [DONE]\n\n", {
    headers: { "content-type": "text/event-stream" },
  });
}

function call(boxes: number, depot: string, extra = {}) {
  const fn = { name: "dispatch", arguments: JSON.stringify({ depot, boxes, ...extra }) };
  const message = { tool_calls: [{ type: "function", id: "a", function: fn }] };
  return Response.json({ choices: [{ message, finish_reason: "tool_calls" }] });
}

async function fixture(answer: (index: number) => Response) {
  let sent = 0;
  const server = Bun.serve({
    hostname: "127.0.0.1", port: 0,
    async fetch(req) {
      const body = await req.text();
      if (req.method !== "POST" || req.headers.get("authorization") !== "Bearer fixture") return new Response(null, { status: 401 });
      if (sent >= 7 && !body.includes("dispatch")) return new Response(null, { status: 400 });
      return answer(sent++);
    },
  });
  try {
    if (!server.port) throw new Error("Missing test port");
    return await review({ port: server.port, modelId: "fixture", key: "fixture" }, AbortSignal.timeout(5000));
  } finally {
    await server.stop(true);
  }
}

test("short and long reference questions and tool arguments must each match", async () => {
  const result = await fixture((i) => {
    if (i === 7) return call(19, "NORTH");
    if (i === 8) return call(35, "EAST");
    return reply(expected[i] + "\n");
  });
  expect(result).toEqual({ passed: labels, failed: [], errors: [] });
});

test("extra text, extra arguments and a stale quantity fail independently, HTTP errors stay visible", async () => {
  const result = await fixture((i) => {
    if (i === 1) return reply("It is 22:23");
    if (i === 5) return new Response("private failure", { status: 503 });
    if (i === 7) return call(19, "NORTH", { extra: true });
    if (i === 8) return call(43, "EAST");
    return reply(expected[i]);
  });
  expect(result.failed).toEqual(["short-clock", "long-balance", "short-tool", "long-tool"]);
  expect(result.errors).toEqual(["long-balance"]);
  expect(JSON.stringify(result)).not.toContain("private failure");
});
