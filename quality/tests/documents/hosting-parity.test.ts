import { expect, test } from "bun:test";
import { hostingParity } from "../../src/documents/hosting-parity.ts";
import { readRepoFile, REPO_ROOT } from "../../src/repository.ts";

const PLAN = "docs/plans/hosted-applications-plan.md";
const INVENTORY = "crates/anima-cli/tests/it/coverage/hosting.json";
const INVENTORY_UI_CASE = "apps/client/src/lib/hosting/contracts/inventory.svelte.test.ts";
const CATALOGUE_UI_CASE = "apps/client/src/lib/catalogue/view.svelte.test.ts";

const read = (path: string): string => readRepoFile(REPO_ROOT, path);
const withEdit = (file: string, edit: (body: string) => string) =>
  (path: string): string => path === file ? edit(read(path)) : read(path);

test("a documents-only plan edit cannot add or remove an unmapped Hosting workflow", () => {
  expect(hostingParity(read)).toEqual([]);
  const missing = withEdit(PLAN, (body) => body.replace(/^\| H75 \|[^\n]*\n/m, ""));
  const added = withEdit(PLAN, (body) => body.replace(/^\| H127 \|/m, "| H129 | A new Hosting workflow |\n| H127 |"));
  expect(hostingParity(missing)[0]?.detail).toContain("workflow rows must match");
  expect(hostingParity(added)[0]?.detail).toContain("H129");
});

test("runtime inventory keeps H78's exact mapping and its runnable cases", () => {
  const unmapped = withEdit(INVENTORY, (body) => {
    const inventory = JSON.parse(body) as { workflows: { task: string; cli: string[] }[] };
    const workflow = inventory.workflows.find((row) => row.task === "H78");
    if (workflow === undefined) throw new Error("The H78 row is missing");
    workflow.cli = workflow.cli.filter((entry) => entry !== "containers list");
    return JSON.stringify(inventory);
  });
  const noCase = withEdit(INVENTORY_UI_CASE, (body) => body.replace("reads protected detail only", "does not exercise protected detail"));
  const prose = withEdit(INVENTORY, (body) => body.replace("Compare stable identity, last report and stale state", "Runtime verified"));
  expect(hostingParity(unmapped)[0]?.detail).toContain("H78 runtime state");
  expect(hostingParity(noCase)[0]?.detail).toContain("H78 runtime state");
  expect(hostingParity(prose)[0]?.detail).toContain("H66 needs an explicit known gap");
});

test("the catalogue runtime state requires the named client acceptance", () => {
  const noCase = withEdit(CATALOGUE_UI_CASE, (body) => body.replace("featured links open only available recipes", "featured links"));
  expect(hostingParity(noCase)[0]?.detail).toContain("H72 runtime state");
});
