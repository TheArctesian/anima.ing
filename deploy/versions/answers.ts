// ROL-069: the answers of the previous hub while the candidate migrates. The count is pure; the
// loop takes its clock as a parameter (CQ-021).
import { SYSTEM_CLOCK, type Clock } from "./processes.ts";

/** ROL-069: an answer of the previous hub must not wait more than this while the candidate migrates. */
export const LONGEST_ANSWER_MS = 1000;

export interface Answers {
  count: number;
  failed: number;
  slowestMs: number;
  /** The first failure, as the hub said it; it holds no secret (api.ts gives only error messages). */
  firstFailure?: string;
}

export const NO_ANSWERS: Answers = { count: 0, failed: 0, slowestMs: 0 };

export function counted(answers: Answers, ms: number, failure?: string): Answers {
  const next = { count: answers.count + 1, failed: answers.failed, slowestMs: Math.max(answers.slowestMs, ms), ...(answers.firstFailure === undefined ? {} : { firstFailure: answers.firstFailure }) };
  if (failure === undefined) return next;
  return { ...next, failed: next.failed + 1, firstFailure: answers.firstFailure ?? failure };
}

/** Undefined when the answers obey ROL-069; else the reason, for the message of the gate. */
export function refusal(answers: Answers, limitMs = LONGEST_ANSWER_MS): string | undefined {
  if (answers.count === 0) return "the previous hub gave no answer while the candidate migrated";
  if (answers.failed > 0) return `${answers.failed} of ${answers.count} answers of the previous hub failed while the candidate migrated; the first: ${answers.firstFailure ?? "?"}`;
  if (answers.slowestMs > limitMs) return `an answer of the previous hub waited ${answers.slowestMs} ms while the candidate migrated; the limit is ${limitMs} ms`;
  return undefined;
}

export interface Probe {
  stop: () => Promise<Answers>;
}

/** Asks `ask` again and again, `everyMs` apart, until `stop`; each answer is timed by `clock`. */
export function probe(ask: () => Promise<unknown>, everyMs: number, clock: Clock = SYSTEM_CLOCK): Probe {
  let answers = NO_ANSWERS;
  let stopped = false;
  const loop = (async () => {
    while (!stopped) {
      const started = clock.now();
      try {
        await ask();
        answers = counted(answers, clock.now() - started);
      } catch (error) {
        answers = counted(answers, clock.now() - started, error instanceof Error ? error.message : String(error));
      }
      await clock.sleep(everyMs);
    }
  })();
  return {
    stop: async () => {
      stopped = true;
      await loop;
      return answers;
    },
  };
}
