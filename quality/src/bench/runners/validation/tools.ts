// The pilot tests streamed record_number calls separately. Require exactly
// one complete structured call on the non-streaming OpenAI path as well.
import { localPost } from "../probe/request.ts";
import type { Endpoint } from "../probe.ts";

interface Shipment { depot: string; boxes: number }

const tool = {
  type: "function",
  function: {
    name: "dispatch",
    description: "Record the total number of boxes to send to one depot.",
    parameters: {
      type: "object", additionalProperties: false, required: ["depot", "boxes"],
      properties: { depot: { type: "string", enum: ["NORTH", "SOUTH", "EAST", "WEST"] }, boxes: { type: "integer" } },
    },
  },
};

function object(input: unknown): Record<string, unknown> {
  if (input === null || typeof input !== "object" || Array.isArray(input)) throw new Error("Expected object");
  return input as Record<string, unknown>;
}

function only(rows: unknown) {
  if (!Array.isArray(rows) || rows.length !== 1) throw new Error("Expected a single result");
  return object(rows[0]);
}

function matches(body: unknown, expected: Shipment) {
  const result = object(body);
  if (result.error != null) return false;
  const choice = only(result.choices);
  if (choice.finish_reason !== "tool_calls") return false;
  const call = only(object(choice.message).tool_calls);
  if (call.type !== "function" || typeof call.id !== "string" || !call.id.trim()) return false;
  const fn = object(call.function);
  if (fn.name !== "dispatch" || typeof fn.arguments !== "string") return false;
  const args = object(JSON.parse(fn.arguments));
  return Object.keys(args).length === 2 && args.depot === expected.depot && args.boxes === expected.boxes;
}

export async function dispatch(endpoint: Endpoint, prompt: string, expected: Shipment, parent: AbortSignal) {
  const signal = AbortSignal.any([parent, AbortSignal.timeout(45_000)]);
  const body = JSON.stringify({
    model: endpoint.modelId, temperature: 0, stream: false, max_tokens: 128,
    chat_template_kwargs: { enable_thinking: false }, tools: [tool], tool_choice: "required",
    messages: [{ role: "user", content: prompt + " Call dispatch exactly once with the total. Do not reply in words." }],
  });
  return localPost(endpoint, { body, accept: "application/json" }, signal, async (reply) => {
    signal.throwIfAborted();
    if (reply.statusCode !== 200) throw new Error("Tool request failed");
    let text = "";
    reply.setEncoding("utf8");
    for await (const chunk of reply) {
      if (typeof chunk !== "string" || text.length + chunk.length > 262144) throw new Error("Invalid reply");
      text += chunk;
    }
    return matches(JSON.parse(text), expected);
  });
}
