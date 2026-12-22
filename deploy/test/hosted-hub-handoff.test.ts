import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { join } from "node:path";

interface Job { needs: string[]; if: string; name: string; steps: { run?: string }[] }
function workflow(file: string) {
  const raw = readFileSync(join(import.meta.dir, "../../.github/workflows", file), "utf8");
  return (Bun.YAML.parse(raw) as { jobs: Record<string, Job> }).jobs;
}

test("nightly publication requires a smoke-tested hub from the qualified tree", () => {
  const jobs = workflow("nightly.yml");
  const hub = JSON.stringify(jobs["hub"]);
  expect(hub).toContain("inputs.source");
  expect(hub).toContain("inputs.tree");
  expect(hub).toContain("deploy/bin/smoke-hub-image");
  expect(hub).not.toContain("secrets.");
  const publish = jobs["publish"];
  if (!publish) throw new Error("Missing nightly publisher");
  expect(publish.needs).toEqual(["sign", "hub"]);
  expect(publish.if).toContain("needs.hub.result == 'success'");
  const script = publish.steps.map((step) => step.run).join("\n");
  expect(script).toContain("hub/$VERSION/$SOURCE/$GITHUB_RUN_ATTEMPT");
  expect(script).toContain('cmp - "$file.sha256"');
  expect(script.indexOf('cmp - "$file.sha256"')).toBeLessThan(script.indexOf("release publish"));
});

test("the pool receipt binds the digest after staging advances", () => {
  const receipt = workflow("staging.yml")["hosted-nightly"];
  if (!receipt) throw new Error("Missing nightly receipt");
  expect(receipt.needs).toEqual(["select", "nightly", "advance"]);
  expect(receipt.if).toContain("vars.ANIMA_NIGHTLY_PUBLISH == 'on'");
  expect(receipt.name).toBe("Nightly hub ${{ needs.select.outputs.source }} ${{ needs.nightly.outputs.hub_digest }}");
});
