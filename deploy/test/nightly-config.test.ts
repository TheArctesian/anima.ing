import { expect, test } from "bun:test";
import { createHash, createHmac } from "node:crypto";
import { mkdtempSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

const root = join(import.meta.dir, "../..");
const config = join(root, "apps/desktop/src-tauri/tauri.conf.json");

function configure(key: string, target = "darwin-universal") {
  return Bun.spawnSync(["sh", join(root, "deploy/bin/nightly-config"), config, target], {
    env: { ...process.env, NIGHTLY_UPDATER_PUBLIC_KEY: key },
  });
}

test.skipIf(process.platform === "win32")("the opt-in bundle uses separate updater trust and refuses a renamed stable key", () => {
  const stable = JSON.parse(readFileSync(config, "utf8"));
  const packet = Buffer.from(stable.plugins.updater.pubkey, "base64").toString().trim().split("\n")[1];
  const key = (bytes: string) => Buffer.from(`untrusted comment: Synthetic test key\n${bytes}\n`).toString("base64");
  expect(configure(key(packet)).exitCode).not.toBe(0);
  // A syntactically valid synthetic packet, with different key bytes.
  const other = key(`${packet.slice(0, -1)}${packet.endsWith("A") ? "B" : "A"}`);
  const result = configure(other);
  expect(result.exitCode).toBe(0);
  const nightly = JSON.parse(result.stdout.toString());
  expect(nightly.identifier).toBe(`${stable.identifier}.nightly`);
  expect(nightly.productName).toBe(`${stable.productName} Nightly`);
  const linux = configure(other, "linux-x86_64");
  expect(linux.exitCode).toBe(0);
  expect(JSON.parse(linux.stdout.toString()).productName).toBe(stable.productName);
  expect(nightly.plugins.updater).toEqual({
    pubkey: other,
    endpoints: ["https://nightly-releases.anima.ing/{{target}}-{{arch}}/latest.json"],
    allowDowngrades: false,
    requireSignedVersion: true,
  });
});

test("the staging call forwards every nightly credential by name", () => {
  const workflows = join(root, ".github", "workflows");
  const nightly = readFileSync(join(workflows, "nightly.yml"), "utf8");
  const staging = readFileSync(join(workflows, "staging.yml"), "utf8");
  const called = Bun.YAML.parse(nightly) as {
    on: { workflow_call: { secrets?: Record<string, unknown> } };
    jobs: Record<string, { environment?: string; steps?: { env?: Record<string, string> }[] }>;
  };
  const caller = Bun.YAML.parse(staging) as {
    jobs: Record<string, { uses?: string; secrets?: Record<string, string> }>;
  };
  // The two jobs that mint the nightly session hold the parent token of the bucket (task U2 adds the daemon).
  const { publish, "daemon-publish": daemonPublish, ...calledJobs } = called.jobs;
  const names = [...new Set(Array.from(JSON.stringify(calledJobs).matchAll(/\bsecrets\.([A-Z][A-Z0-9_]+)\b/g), (match) => match[1]))].sort();
  const call = Object.values(caller.jobs).find((job) => job.uses === "./.github/workflows/nightly.yml");
  const bindings = call?.secrets ?? {};
  expect(names.length).toBeGreaterThan(0);
  const parent = ["R2_ACCESS_KEY_ID", "R2_SECRET_ACCESS_KEY"];
  expect(Object.keys(called.on.workflow_call.secrets ?? {}).sort()).toEqual([...names, ...parent].sort());
  expect(Object.keys(bindings).sort()).toEqual([...names, ...parent].sort());
  for (const holder of [publish, daemonPublish]) {
    expect(holder?.environment).toBe("release-publish");
    const parentSteps = holder?.steps?.map((step) =>
      parent.filter((name) => Object.values(step.env ?? {}).some((value) => value.includes(`secrets.${name}`))),
    ).filter((step) => step.length > 0);
    expect(parentSteps).toEqual([parent]);
  }
  for (const name of Object.keys(bindings)) {
    expect(bindings[name]?.replace(/\s/g, "")).toBe("$" + "{{secrets." + name + "}}");
  }
});

test.skipIf(process.platform === "win32")("the release parent issues a temporary session exclusively for nightly objects", () => {
  const folder = mkdtempSync(join(tmpdir(), "nightly-r2-"));
  const account = "a".repeat(32);
  const endpoint = `${account}.r2.cloudflarestorage.com`;
  const keyId = "synthetic-parent-id";
  const parent = "synthetic-parent-secret";
  try {
    const result = Bun.spawnSync(["python3", join(root, "deploy/bin/nightly-r2-session.py"), folder], {
      env: { ANIMA_RELEASES_ENDPOINT: `https://${endpoint}/`, R2_ACCESS_KEY_ID: keyId, R2_SECRET_ACCESS_KEY: parent },
    });
    expect(result.exitCode).toBe(0);
    expect(result.stdout.toString()).toBe("");
    const packet = Buffer.from(readFileSync(join(folder, "session"), "utf8"), "base64").toString();
    expect(packet.startsWith("jwt/")).toBe(true);
    const jwt = packet.slice(4);
    const [header, payload, signature] = jwt.split(".");
    expect(signature).toBe(createHmac("sha256", parent).update(`${header}.${payload}`).digest("base64url"));
    expect(JSON.parse(Buffer.from(header, "base64url").toString()).alg).toBe("HS256");
    const { iat, exp, ...scope } = JSON.parse(Buffer.from(payload, "base64url").toString());
    expect(scope).toEqual({ iss: keyId, sub: account, aud: endpoint, bucket: "anima-nightlies", scope: "object-read-write" });
    expect(exp - iat).toBe(1200);
    expect(readFileSync(join(folder, "id"), "utf8")).toBe(keyId);
    expect(readFileSync(join(folder, "secret"), "utf8")).toBe(createHash("sha256").update(jwt).digest("hex"));
    expect(result.stderr.toString()).toBe("");
  } finally {
    rmSync(folder, { recursive: true, force: true });
  }
});

test("the nightly and the release both install nasm for the encoder of the gateway (DRS-004)", () => {
  for (const name of ["release.yml", "nightly.yml"]) {
    const text = readFileSync(join(root, ".github", "workflows", name), "utf8");
    const packages = /apt-get install -y --no-install-recommends \\\n\s+build-essential ([^|]*?[^\\])\n/.exec(text)?.[1] ?? "";
    expect(packages.split(/[\s\\]+/)).toContain("nasm");
  }
});

test("the lab of the gateway measures the encoder of the releases, with nasm (RA-076, DRS-004)", () => {
  const lab = readFileSync(join(root, ".github", "workflows", "gateway-lab.yml"), "utf8");
  const install = lab.indexOf("apt-get install -y --no-install-recommends nasm");
  expect(install).toBeGreaterThan(0);
  expect(install).toBeLessThan(lab.indexOf("lab.sh test"));
});
