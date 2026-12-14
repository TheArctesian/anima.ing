import { describe, expect, test } from "bun:test";
import type { Document } from "../../src/documents/documents.ts";
import { queueRows } from "../../src/documents/queue.ts";
import { check } from "./kit.ts";

describe("PLN-023 the operator queue and the tasks for an agent", () => {
  const priorities = (waits: string) => ({
    path: "docs/plan/priorities.md",
    text: `| Row | Tier | Work | Category | State | Waits for |\n| --- | --- | --- | --- | --- | --- |\n| 4.1 | 0 | The engine | See | In progress | ${waits} |\n`,
  });
  const plan = { path: "docs/plans/compute-plan.md", text: "---\nkind: Plan\nstate: Draft\nevidence: none\n---\n\n| Number | Decision | Result |\n| --- | --- | --- |\n| OD-C1 | Which store? | Postgres. |\n| OD-C2 | Which port? | **Decided: 80.** |\n| OD-C3 | Is the port closed when the client is closed? | Not decided. Yes is better. |\n| D-1 | Which name? | Anima. |\n" };
  const only = (documents: Document[]) => check(documents).filter((line) => line.includes("agent-task") || line.includes("queue"));

  test("a task for an agent needs a link, and its document has a state that permits a build", () => {
    const approved = { ...plan, text: plan.text.replace("state: Draft", "state: Approved") };
    expect(only([priorities("Agent: C1 of [the plan](../plans/compute-plan.md). Operator: OD-C1"), approved])).toEqual([]);
    expect(only([priorities("Operator: approval. Agent: nothing before it")])).toEqual([]);
    expect(only([priorities("Agent: build the model service")])).toEqual(["docs/plan/priorities.md: agent-task-without-link row 4.1"]);
    const proposal = (state: string) => ({ path: "docs/proposals/update.md", text: `---\nkind: Proposal\nstate: ${state}\nevidence: none\n---\n` });
    const inProposal = priorities("Agent: U3 of [the update](../proposals/update.md#tasks)");
    expect(only([inProposal, proposal("Draft")])).toEqual([
      "docs/plan/priorities.md: agent-task-in-unapproved-document row 4.1: docs/proposals/update.md is Draft",
    ]);
    // PLN-007: a ruling can name a task of a proposal whose direction is decided.
    expect(only([inProposal, proposal("Direction decided")])).toEqual([]);
    expect(only([priorities("Agent: None. Operator: approval")])).toEqual([]);
  });

  test("the queue has the rows that wait for the operator, the open decisions and the drafts", () => {
    const rows = queueRows([priorities("Operator: OD-C1"), plan]);
    expect(rows).toContain("| 4.1 | The engine | Operator: OD-C1 |");
    expect(rows).toContain("| OD-C1 | Which store? | Postgres. | [plans/compute-plan.md](plans/compute-plan.md) |");
    // A question with the word closed, and a result that says Not decided, are open.
    expect(rows).toContain("| OD-C3 | Is the port closed when the client is closed? | Not decided. Yes is better. |");
    expect(rows).not.toContain("OD-C2");
    expect(rows).toContain("| [plans/compute-plan.md](plans/compute-plan.md) | Plan | Draft |");
  });

  test("a queue that does not agree with the documents fails", () => {
    const documents = [priorities("Operator: OD-C1"), plan];
    const queue = { path: "docs/operator-queue.md", text: queueRows(documents) };
    expect(only([queue, ...documents])).toEqual([]);
    expect(only([{ ...queue, text: queue.text.replace("Which store?", "Which shop?") }, ...documents])).toEqual([
      "docs/operator-queue.md: queue-out-of-date run `bun run quality:register`",
    ]);
  });

});

describe("PLN-023 what the queue lists", () => {
  const asking = (id = "D-1") => ({ path: "docs/plans/one-click/s1-link-tasks.md", text: `| ID | Question | Recommendation |\n| --- | --- | --- |\n| ${id} | Which name? | Anima. |\n` });
  const plan = { path: "docs/plans/compute-plan.md", text: "| ID | Decision | Reason |\n| --- | --- | --- |\n| D-1 | Which name? | Anima. |\n" };
  const priorities = (waits: string) => ({
    path: "docs/plan/priorities.md",
    text: `| Row | Tier | Work | Category | State | Waits for |\n| --- | --- | --- | --- | --- | --- |\n| 4.1 | 0 | The engine | See | In progress | ${waits} |\n`,
  });
  const only = (documents: Document[]) => check(documents).filter((line) => line.includes("agent-task") || line.includes("queue"));

  test("a recorded decision is not in the queue, and a question that waits for the operator is", () => {
    expect(queueRows([plan])).not.toContain("D-1");
    expect(queueRows([asking()])).toContain("| D-1 | Which name? | Anima. | [plans/one-click/s1-link-tasks.md](plans/one-click/s1-link-tasks.md) |");
    const questions = { path: "docs/proposals/power-health.md", text: "| ID | Question | Recommendation |\n| --- | --- | --- |\n| Q1 | Which limit? | Ten. |\n" };
    expect(queueRows([questions])).toContain("| Q1 | Which limit? | Ten. |");
  });

  test("the same number in two documents gives two rows", () => {
    const other = { ...asking(), path: "docs/plans/one-click/s2-vnc-tasks.md" };
    const rows = queueRows([asking(), other]).split("\n").filter((line) => line.startsWith("| D-1 |"));
    expect(rows).toHaveLength(2);
  });

  test("an older check is open only when its last cell is", () => {
    const checks = (state: string) => ({
      path: "docs/need-human-testing.md",
      text: `## Checks that other documents hold\n\n| Check | State |\n| --- | --- |\n| Open the door | ${state} |\n`,
    });
    expect(queueRows([checks("Passed")])).not.toContain("Open the door");
    expect(queueRows([checks("Open. It waits for a device.")])).toContain("| Open the door | Open. It waits for a device. |");
  });

  test("every Agent clause of a row needs a link, and a lower-case word is prose", () => {
    expect(only([priorities("Agent: A1 of [the plan](../plans/compute-plan.md). Agent: build the service")])).toEqual([
      "docs/plan/priorities.md: agent-task-without-link row 4.1",
    ]);
    expect(only([priorities("Operator: approval; the agent: builds it")])).toEqual([]);
  });

  test("a queue or a register without markers fails with its signal", () => {
    expect(only([{ path: "docs/operator-queue.md", text: "no markers" }])).toEqual([
      "docs/operator-queue.md: queue-without-list the two marker comments of the generated part are missing",
    ]);
  });
});

describe("PLN-014 the human checks that the queue lists", () => {
  const list = (text: string) => ({ path: "docs/need-human-testing.md", text });
  const listed = (text: string) =>
    queueRows([list(text)])
      .split("\n")
      .filter((line) => line.startsWith("| HT-"));
  const table = (...rows: string[]) => `## Open\n\n| Entry | Subject | Needs | State |\n| --- | --- | --- | --- |\n${rows.join("\n")}\n\n`;
  const only = (documents: Document[]) => check(documents).filter((line) => line.includes("human-check"));

  test("an entry with an h2 heading does not hide the entries after it", () => {
    const text = `${table()}### HT-001: the first check\n\nResult: Open.\n\n## HT-002 — the second check\n\nStatus: Open.\n\n### HT-003: the third check\n\nState: Open.\n\n## HT-004 — the fourth check\n\n**State.** Open for the client.\n`;
    expect(listed(text)).toEqual(["| HT-001 | the first check |", "| HT-002 | the second check |", "| HT-003 | the third check |", "| HT-004 | the fourth check |"]);
  });

  test("the state line of an entry decides, not the section that holds it", () => {
    const text = `${table()}### HT-001: passed under Open\n\nResult: Passed (operator, 2026-11-23).\n\n## Deferred\n\n### HT-002: deferred\n\nResult: Deferred (R-169).\n\n## Passed\n\n### HT-003: open under Passed\n\nResult: Open.\n\n### HT-004: passed\n\nResult: Passed.\n`;
    expect(listed(text)).toEqual(["| HT-003 | open under Passed |"]);
  });

  test("a Passed entry that still has a row in the table Open is not listed, and the gate names the row", () => {
    const text = `${table("| HT-007 | The pinned Rust version | A Linux computer | Passed |")}### HT-007: the pinned Rust version\n\nResult: Passed (operator, 2026-11-23).\n`;
    expect(listed(text)).toEqual([]);
    expect(only([list(text)])).toEqual(['docs/need-human-testing.md: human-check-row-not-open HT-007 is Passed and has a row in the table "Open"']);
  });

  test("an entry with no state line takes the state of its row, and is Open with no row", () => {
    const text = `${table("| HT-001 | Row passed | A computer | Passed |")}### HT-001: no state line, row passed\n\nSteps.\n\n## Passed\n\n### HT-002: no state line and no row\n\nSteps.\n`;
    expect(listed(text)).toEqual(["| HT-002 | no state line and no row |"]);
  });

  test("a check that the operator closed with no run is not listed, and its row in the table Open fails the gate", () => {
    const closed = "### HT-118: a slow test\n\nResult: Closed by the operator on 2026-12-10, with no run recorded (chat, 2026-12-10).\n";
    expect(listed(`${table()}## Passed\n\n${closed}`)).toEqual([]);
    expect(only([list(`${table("| HT-118 | A slow test | A computer | Closed |")}${closed}`)])).toEqual([
      'docs/need-human-testing.md: human-check-row-not-open HT-118 is Closed and has a row in the table "Open"',
    ]);
  });

  test("an entry that only points to the same check is not listed", () => {
    const text = `${table()}### HT-094: Same check as HT-084\n### HT-084: the battery of a real laptop\n\nResult: Open.\n`;
    expect(listed(text)).toEqual(["| HT-084 | the battery of a real laptop |"]);
  });

  test("a state line that disagrees with the row of the entry fails the gate", () => {
    const text = `${table("| HT-001 | A check | A computer | Open |")}### HT-001: a check\n\nResult: Failed (operator, 2026-12-01).\n`;
    expect(only([list(text)])).toEqual(['docs/need-human-testing.md: human-check-state-differs HT-001 says Failed and its row in the table "Open" says Open']);
    expect(only([list(text.replace("Result: Failed (operator, 2026-12-01).", "Result: Open."))])).toEqual([]);
  });

  test("a table in an entry under the older checks is not a row of an older check", () => {
    const text = "## Checks that other documents hold\n\n| Check | Result |\n| --- | --- |\n| O-4 | Open |\n\n## HT-258 — A check\n\n**State.** Passed.\n\n| Step | Result |\n| --- | --- |\n| Reboot | Open |\n";
    expect(queueRows([list(text)])).toContain("| O-4 | Open |");
    expect(queueRows([list(text)])).not.toContain("Reboot");
    expect(listed(text)).toEqual([]);
  });
});
