// PE-T2 of planning-evidence-plan.md: the conductor checks `dev` before it builds a train.
import { faultLine } from "./finish.ts";

/** The documents gate (PLN-017), as `finishMerge` runs it on each merge commit. */
export const DOCUMENTS_GATE: readonly string[] = ["bun", "run", "quality:documents"];

/**
 * The first fault of the documents gate on the tree in `root`, or undefined when the gate passes.
 * When `dev` itself fails, each merge commit of a train fails too, and the train would hold back
 * each branch of its batch for a fault that no branch brought. A gate that cannot start is a fault.
 */
export function devFault(root: string, gate: readonly string[] = DOCUMENTS_GATE): string | undefined {
  const command = gate.join(" ");
  try {
    const done = Bun.spawnSync([...gate], { cwd: root, stdout: "pipe", stderr: "pipe" });
    if (done.exitCode === 0) return undefined;
    return faultLine(`${done.stderr.toString()}\n${done.stdout.toString()}`) ?? `\`${command}\` failed and wrote nothing`;
  } catch {
    return `\`${command}\` did not start`;
  }
}
