// HT-441. RustingStrata can answer /v1/models before the first generation
// starts compiling. Aborting that generation must release worker supervision.
import { expect, test } from "bun:test";
import { probe } from "../../../src/bench/runners/probe.ts";

for (const phase of ["before headers", "before the first body chunk"]) {
  test("interrupt a pending local generation " + phase, async () => {
    const control = new AbortController();
    let release: () => void = () => undefined;
    const wait = new Promise<void>((resolve) => { release = resolve; });
    const server = Bun.serve({
      hostname: "127.0.0.1", port: 0,
      async fetch(request) {
        await request.text();
        setTimeout(() => { control.abort("private reason"); }, 10);
        if (phase === "before headers") await wait;
        const body = new ReadableStream<Uint8Array>({
          async start(controller) {
            await wait;
            controller.close();
          },
        });
        return new Response(body, { headers: { "Content-Type": "text/event-stream" } });
      },
    });
    try {
      if (!server.port) throw new Error("Missing test port");
      const endpoint = { modelId: "fixture", port: server.port };
      const pending = probe(endpoint, "fixture", 8, control.signal);
      const timeout = Bun.sleep(1500).then(() => "unexpected wait for HTTP response");
      await expect(Promise.race([pending, timeout])).rejects.toThrow(/^Local runner probe interrupted$/u);
    } finally {
      release();
      await server.stop(true);
    }
  });
}
