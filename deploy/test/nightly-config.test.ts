import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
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
