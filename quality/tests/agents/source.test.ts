import { afterAll, describe, expect, test } from "bun:test";
import { RegistryError } from "../../src/agents/registry.ts";
import { LARGEST, readRegistry } from "../../src/agents/source.ts";

const answers: Record<string, () => Response> = {
  "/good": () => Response.json({ version: "1.0.0" }),
  "/moved": () => Response.redirect("/good"),
  "/broken": () => new Response("evilword", { status: 200 }),
  "/refused": () => Response.json({ version: "1.0.0" }, { status: 503 }),
  "/large": () => new Response(`"${"a".repeat(LARGEST)}"`),
};
const server = Bun.serve({ port: 0, hostname: "127.0.0.1", fetch: (request) => answers[new URL(request.url).pathname]?.() ?? new Response(null, { status: 404 }) });
afterAll(() => server.stop(true));

async function faultOf(path: string): Promise<string> {
  try {
    await readRegistry(new URL(path, server.url).href);
  } catch (error) {
    if (error instanceof RegistryError) return error.message;
    throw error;
  }
  return "none";
}

describe("the reading of the registry (THR-351)", () => {
  test("a good answer is read", async () => {
    expect(await readRegistry(new URL("/good", server.url).href)).toEqual({ version: "1.0.0" });
  });

  test("a different address, a refusal, a large answer and text that is not JSON are refused", async () => {
    expect(await faultOf("/moved")).toBe("the registry was not read, or it is not JSON");
    expect(await faultOf("/refused")).toBe("the registry answered 503");
    expect(await faultOf("/large")).toBe("the registry is larger than expected");
    expect(await faultOf("/broken")).toBe("the registry was not read, or it is not JSON");
  });
});
