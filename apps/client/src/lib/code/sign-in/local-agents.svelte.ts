import type { CallResult } from '$lib/agent-threads/live/live.svelte';
import type { ModelStatuses } from '$lib/agent-threads/live/models';
import type { Action } from '$lib/agent-threads/live/run';
import { SIGN_INS, type SignInProgram } from '$lib/agent-threads/live/wire/sign-in';

/** How a program that signs in on this computer stands here. `unknown`: the runner or the program did not say. */
export type LocalStanding = 'signed_in' | 'signed_out' | 'missing' | 'asking' | 'unknown';

const LOOK_AGAIN_MS = 1_000;
/** A program that does not answer in this many looks is left alone until the next load. */
const MOST_LOOKS = 40;
export const LOCAL_PROGRAMS = Object.keys(SIGN_INS) as readonly SignInProgram[];

function standingOf(statuses: ModelStatuses | undefined, program: SignInProgram): LocalStanding {
  const status = statuses?.[program];
  if (status === undefined) return 'unknown';
  if (status.signedOut === true) return 'signed_out';
  switch (status.state) {
    case 'listed':
      return 'signed_in';
    case 'missing':
      return 'missing';
    case 'asking':
    case 'not_asked':
      return 'asking';
    case 'failed':
      return 'unknown';
  }
}

/** The programs of this computer that sign in through the runner (THR-358): installed, and signed in. */
export class LocalAgents {
  standings = $state.raw<Readonly<Record<SignInProgram, LocalStanding>>>({ copilot: 'asking', opencode: 'asking' });
  /** Why the runner gave no answer at the last look. */
  problem = $state.raw<string | null>(null);
  #attempt = 0;
  #timer: ReturnType<typeof setTimeout> | undefined;

  constructor(readonly call: (action: Action) => Promise<CallResult>) {}

  async load(): Promise<void> {
    this.stop();
    await this.#look(this.#attempt, MOST_LOOKS);
  }

  stop(): void {
    this.#attempt += 1;
    clearTimeout(this.#timer);
  }

  async #look(attempt: number, left: number): Promise<void> {
    const result = await this.call({ call: 'models' });
    if (attempt !== this.#attempt) return;
    this.problem = result.ok ? null : result.words;
    const statuses = result.ok && result.outcome.outcome === 'models' ? result.outcome.statuses : undefined;
    const settled = (standing: LocalStanding): LocalStanding => (standing === 'asking' && left === 0 ? 'unknown' : standing);
    this.standings = { copilot: settled(standingOf(statuses, 'copilot')), opencode: settled(standingOf(statuses, 'opencode')) };
    if (!Object.values(this.standings).includes('asking')) return;
    this.#timer = setTimeout(() => void this.#look(attempt, left - 1), LOOK_AGAIN_MS);
  }
}
