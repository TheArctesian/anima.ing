// C3-AUTO, HT-441. Fixed synthetic references selected before any generations.
// Never save a prompt, model output or authorization header in a result.
import { probe, type Endpoint } from "../probe.ts";
import { dispatch } from "./tools.ts";

function ledger(note: string) {
  const lines = Array.from({ length: 60 }, (_, i) =>
    "Note " + String(100 + i) + " | zone " + String(i % 8) + " | shipped " + String(i + 2) + " units of gravel.");
  lines.splice(31, 0, note);
  return lines.join("\n") + "\n";
}

const questions = [
  ["short-balance", "Start with 104 coins. Spend 37, then 18. How many are left? Return only digits.", "49"],
  ["short-clock", "A train leaves at 19:45. It runs for 2 hours 38 minutes. Reply only with arrival time in 24-hour HH:MM.", "22:23"],
  ["short-case", "Convert BETA-31 to lowercase, preserving punctuation. Return only the result.", "beta-31"],
  ["short-order", "Sort 17, 5, 2, 11 numerically, smallest first. Output only a comma-separated list without spaces.", "2,5,11,17"],
  ["long-lookup", ledger("Note ZX9 | code LARCH | shipped 87 units of tin.") +
    "Which code appears in note ZX9? Return only the uppercase code.", "LARCH"],
  ["long-balance", ledger("Note AZ6 | received 164 bolts, reserved 25, discarded 7 others.") +
    "How many unreserved, undiscarded bolts from AZ6 remain? Reply only with digits.", "132"],
  ["long-route", ledger("For order YY7: PINE costs 12 and takes 3 days. OAK costs 15 and takes 2 days. ASH costs 17 and takes 1 day.") +
    "For YY7 the budget is 16. Choose the fastest route within budget. Return only its uppercase name.", "OAK"],
] as const;

const calls = [
  ["short-tool", "Send 12 boxes to the NORTH depot and another 7 there.", "NORTH", 19],
  ["long-tool", ledger("Order JR4: send 43 boxes to EAST. Correction: cancel 8 of those boxes.") +
    "Process only order JR4 after its correction.", "EAST", 35],
] as const;

export async function review(endpoint: Endpoint, signal: AbortSignal) {
  const passed: string[] = [];
  const failed: string[] = [];
  const errors: string[] = [];
  const check = async (label: string, trial: () => Promise<boolean>) => {
    try {
      const result = await trial();
      (result ? passed : failed).push(label);
    } catch {
      if (signal.aborted) throw new Error("Runner review interrupted");
      failed.push(label);
      errors.push(label);
    }
  };
  for (const [label, prompt, expected] of questions) {
    await check(label, async () => {
      const bounded = AbortSignal.any([signal, AbortSignal.timeout(45_000)]);
      return (await probe(endpoint, prompt, 64, bounded)).text.trim() === expected;
    });
  }
  for (const [label, prompt, depot, boxes] of calls) {
    await check(label, () => dispatch(endpoint, prompt, { depot, boxes }, signal));
  }
  return { passed, failed, errors };
}
