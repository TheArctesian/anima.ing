// The scripts of the runner in the deploy: the image check, the host firewall rule and its report
// in preflight (K12 Sections 2.1 and 2.4, task TH214, BOT-031, VPS-005).
import { afterAll, describe, expect, test } from "bun:test";
import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { finish } from "./finished-process.ts";
import { preflight } from "./preflight-fixture.ts";

const BIN = join(import.meta.dir, "..", "bin");

const run = (script: string, args: string[], stdin?: string, env: Record<string, string> = {}) =>
  finish(["sh", join(BIN, script), ...args], { env: { PATH: process.env["PATH"], ...env }, ...(stdin === undefined ? {} : { stdin }) });

const IMAGE_FILES = ["bin/", "bin/bash", "usr/bin/git", "usr/bin/curl", "usr/local/bin/anima-runner", "var/lib/anima-runner/programs/", "usr/lib/node_modules_not/"];

describe.skipIf(process.platform === "win32")("runner image check (BOT-031)", () => {
  test("BOT-031 an image of the files of the contract passes", async () => {
    const result = await run("runner-image-check", ["-"], IMAGE_FILES.join("\n"));
    expect(result.exitCode).toBe(0);
  });

  test.each(["usr/local/bin/claude", "root/.local/bin/codex", "usr/bin/node", "usr/bin/npm", "usr/bin/npx", "usr/local/bin/bun"])(
    "BOT-031 the image fails when %s is in it",
    async (path) => {
      const result = await run("runner-image-check", ["-"], [...IMAGE_FILES, path].join("\n"));
      expect(result.exitCode).toBe(1);
      expect(result.stderr).toContain(path);
    },
  );

  test("BOT-031 a folder of the name of a program fails too, and an empty listing is an error, not a pass", async () => {
    expect((await run("runner-image-check", ["-"], "usr/lib/claude/\n")).exitCode).toBe(1);
    expect((await run("runner-image-check", ["-"], "")).exitCode).toBe(2);
  });
});

const folders: string[] = [];
afterAll(() => {
  for (const folder of folders) rmSync(folder, { recursive: true, force: true });
});

function listing(text: string): string {
  const folder = mkdtempSync(join(tmpdir(), "anima-firewall-"));
  folders.push(folder);
  const file = join(folder, "ruleset.txt");
  writeFileSync(file, text);
  return file;
}

const APPLIED = `table inet anima_filter {
  chain forward {
    ip saddr 172.30.6.0/24 oifname "tailscale0" drop
    ip saddr 172.30.6.0/24 ip daddr { 10.0.0.0/8, 100.64.0.0/10, 127.0.0.0/8, 169.254.0.0/16, 172.16.0.0/12, 192.168.0.0/16 } drop
  }
  chain input {
    ip saddr 172.30.6.0/24 drop
  }
}
`;

describe.skipIf(process.platform === "win32")("runner firewall rule (K12 Section 2.4)", () => {
  test("K12 print writes the three drops for the subnet, to the VPN, the private ranges, the metadata address and the host", async () => {
    const result = await run("runner-firewall", ["print"]);
    expect(result.exitCode).toBe(0);
    expect(result.stdout).toContain('ip saddr 172.30.6.0/24 oifname "tailscale0" drop');
    expect(result.stdout).toContain(
      "ip saddr 172.30.6.0/24 ip daddr { 10.0.0.0/8, 100.64.0.0/10, 127.0.0.0/8, 169.254.0.0/16, 172.16.0.0/12, 192.168.0.0/16 } drop",
    );
    expect(result.stdout).toContain("chain input");
    expect(result.stdout).toContain("ip saddr 172.30.6.0/24 drop");
    expect(result.stdout).not.toMatch(/ip6/);
  });

  test("K12 the subnet follows ANIMA_RUNNER_SUBNET, and a value that is not a network is refused", async () => {
    expect((await run("runner-firewall", ["print"], undefined, { ANIMA_RUNNER_SUBNET: "172.30.9.0/24" })).stdout).toContain("ip saddr 172.30.9.0/24 drop");
    expect((await run("runner-firewall", ["print"], undefined, { ANIMA_RUNNER_SUBNET: "172.30.9.0/24; flush ruleset" })).exitCode).toBe(1);
  });

  test("K12 check says applied for a ruleset that holds the rules, in the table of the VPS or in the table of this script", async () => {
    const result = await run("runner-firewall", ["check", listing(APPLIED)]);
    expect(result.exitCode).toBe(0);
    expect(result.stdout).toContain("applied");
  });

  test.each([
    ["no rule", "table inet anima_filter {\n}\n"],
    ["only the input drop", "table inet anima_filter {\n chain input {\n ip saddr 172.30.6.0/24 drop\n }\n}\n"],
    ["the rules of another subnet", APPLIED.replaceAll("172.30.6.0/24", "172.30.3.0/24")],
  ])("K12 check says pending for %s", async (_name, text) => {
    const result = await run("runner-firewall", ["check", listing(text)]);
    expect(result.exitCode).toBe(1);
    expect(result.stdout).toContain("pending");
  });

  test("K12 apply refuses to run without root, and changes nothing", async () => {
    if (process.getuid?.() === 0) return;
    const result = await run("runner-firewall", ["apply"]);
    expect(result.exitCode).toBe(1);
    expect(result.stderr).toContain("run as root");
  });

  test("K12 preflight firewall says pending when the rule is absent and applied when it is there, and exits 0 in both", async () => {
    const pending = await finish(["sh", join(BIN, "preflight"), "firewall", listing("table inet anima_filter {\n}\n")]);
    expect(pending.exitCode).toBe(0);
    expect(pending.stdout).toContain("preflight: runner firewall pending");
    expect(pending.stdout).toContain("VPS-005");
    const applied = await finish(["sh", join(BIN, "preflight"), "firewall", listing(APPLIED)]);
    expect(applied.exitCode).toBe(0);
    expect(applied.stdout).toContain("preflight: runner firewall applied");
  });

  test("K12 preflight checks the subnet of the runner against 172.30.0.0/16", async () => {
    const outside = await finish(["sh", join(BIN, "preflight"), "networks"], { env: { PATH: process.env["PATH"], ANIMA_RUNNER_SUBNET: "10.9.0.0/24" } });
    expect(outside.exitCode).toBe(1);
    expect(outside.stderr).toContain("ANIMA_RUNNER_SUBNET");
    expect((await preflight("networks")).ok).toBe(true);
  });
});
