import type { Violation } from "../report.ts";

const PLAN = "docs/plans/hosted-applications-plan.md";
const INVENTORY = "crates/anima-cli/tests/it/coverage/hosting.json";
const RUNTIME_CASES = new Map([
  ["H72", {
    cliFile: "crates/anima-cli/tests/it/catalogue/parity.rs",
    uiFile: "apps/client/src/lib/catalogue/view.svelte.test.ts",
    evidence: {
      hub: "Query.catalogueEntries",
      cli: "catalogue list",
      mcp: "anima_catalogue_list",
      ui: "Catalogue list and entry",
      cliCase: "h72_catalogue_filters_and_metadata_agree_across_cli_and_mcp",
      uiCase: "H72: class and exact tag filters narrow the list and featured links open only available recipes",
    },
  }],
  ["H73", {
    cliFile: "crates/anima-cli/tests/it/catalogue/plan.rs",
    uiFile: "apps/client/src/lib/catalogue/plan/plan.svelte.test.ts",
    evidence: {
      hub: "Query.containers",
      cli: "catalogue plan",
      mcp: "anima_catalogue_plan",
      ui: "Catalogue Target plan",
      cliCase: "h73_catalogue_plan_reads_only_the_selected_machine_and_matches_cli_and_mcp",
      uiCase: "H73: the selected recipe and machine read observed ports separately from Install",
    },
  }],
  ["H78", {
    cliFile: "crates/anima-cli/tests/it/containers/hosting.rs",
    uiFile: "apps/client/src/lib/hosting/contracts/inventory.svelte.test.ts",
    evidence: {
      hub: "Query.containers",
      cli: "containers list",
      mcp: "anima_container_list",
      ui: "Applications list, Containers view and selected row",
      cliCase: "h63_inventory_ids_and_hub_refusal_survive_cli_and_mcp",
      uiCase: "H63 inventory preserves the machine refusal and reads protected detail only for the selected target",
    },
  }],
]);

const violation = (detail: string): Violation => ({ path: INVENTORY, signal: "hosting-parity", detail });

function record(value: unknown): Record<string, unknown> | undefined {
  return typeof value === "object" && value !== null && !Array.isArray(value) ? value as Record<string, unknown> : undefined;
}

function plannedTasks(plan: string): string[] {
  const start = plan.indexOf("\n| H65 |");
  const end = plan.indexOf("\n| H127 |", start + 1);
  if (start < 0 || end < 0) return [];
  return [...plan.slice(start, end).matchAll(/^\| (H\d+) \|/gm)].map((match) => match[1] ?? "");
}

function runtimeCase(task: string, row: Record<string, unknown>, read: (path: string) => string): boolean {
  const evidence = record(row["evidence"]);
  const required = RUNTIME_CASES.get(task);
  if (required === undefined || evidence === undefined) return false;
  const exact = Object.entries(required.evidence).every(([key, value]) => evidence[key] === value);
  const mapped = ["hub", "cli", "mcp"].every((key) => {
    const entries = row[key];
    return Array.isArray(entries) && entries.includes(evidence[key]);
  });
  return exact && mapped && row["ui"] === required.evidence.ui
    && read(required.cliFile).includes(`#[tokio::test]\nasync fn ${required.evidence.cliCase}(`)
    && read(required.uiFile).includes(`it('${required.evidence.uiCase}'`);
}

function hasKnownGap(gap: unknown): boolean {
  return typeof gap === "string" && gap.trim() !== ""
    && !/\b(?:runtime verified|parity complete|full parity verified)\b/i.test(gap);
}

function checkState(row: Record<string, unknown>, read: (path: string) => string): Violation[] {
  const task = row["task"];
  if (typeof task !== "string") return [violation("a workflow needs an H number")];
  if (!hasKnownGap(row["gap"])) {
    return [violation(`${task} needs an explicit known gap or remaining acceptance case`)];
  }
  const ui = row["ui"];
  if (ui !== null && (typeof ui !== "string" || ui.trim() === "")) {
    return [violation(`${task} must name its UI action or record the gap`)];
  }
  const state = row["state"];
  if (state === "runtime") return runtimeCase(task, row, read) ? [] : [violation(`${task} runtime state needs its mapped Hub, CLI, MCP and UI cases`)];
  if (RUNTIME_CASES.has(task) || (state !== "discovery" && state !== "gap") || row["evidence"] !== undefined) {
    return [violation(`${task} has an invalid evidence state`)];
  }
  if (ui === null && state !== "gap") return [violation(`${task} has a UI gap`)];
  return [];
}

/** H63 binds the parity plan and discovery inventory, including on a documents-only run. */
export function hostingParity(read: (path: string) => string): Violation[] {
  const source: unknown = JSON.parse(read(INVENTORY));
  const workflows = record(source)?.["workflows"];
  if (!Array.isArray(workflows)) return [violation("the workflow inventory is missing")];
  const planned = plannedTasks(read(PLAN));
  const listed = workflows.map((entry: unknown) => record(entry)?.["task"]);
  if (planned.length === 0 || planned.length !== new Set(planned).size || listed.length !== planned.length
    || listed.some((task, index) => task !== planned[index])) {
    return [violation(`workflow rows must match the H65 through H127 plan table. Expected ${planned.join(", ")}`)];
  }
  const pending = record(source)?.["pending"];
  if (!Array.isArray(pending) || pending.some((entry: unknown) => !listed.includes(record(entry)?.["task"]))) {
    return [violation("pending operations need an existing workflow row")];
  }
  return workflows.flatMap((entry: unknown) => checkState(record(entry) ?? {}, read));
}
