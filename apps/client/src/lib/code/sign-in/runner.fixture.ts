import type { CallResult } from '$lib/agent-threads/live/live.svelte';
import type { Action } from '$lib/agent-threads/live/run';
import type { SignInProgram, SignInStep, SignInWith } from '$lib/agent-threads/live/wire/sign-in';
import type { LocalStanding } from './local-agents.svelte';

export const COPILOT_PAGE =
  'https://github.com/login/oauth/authorize?client_id=Ov23ctDVkRmgkPke0Mmm&redirect_uri=http%3A%2F%2F127.0.0.1%3A50123%2Fcallback&state=made&code_challenge=made&code_challenge_method=S256';

/** A runner of this computer with made answers: the test says how the sign-in stands. */
export class MadeRunner {
  readonly calls: Action[] = [];
  step: SignInStep = { phase: 'starting' };
  standing: LocalStanding = 'signed_out';
  #now: { program: SignInProgram; with: SignInWith } | null = null;

  readonly call = (action: Action): Promise<CallResult> => {
    this.calls.push(action);
    if (action.call === 'models') {
      const state = { signed_in: 'listed', signed_out: 'failed', missing: 'missing', asking: 'asking', unknown: 'failed' } as const;
      const status = { state: state[this.standing], ...(this.standing === 'signed_out' ? { signedOut: true as const } : {}) };
      return Promise.resolve({ ok: true, outcome: { outcome: 'models', models: {}, statuses: { copilot: status, opencode: status } } });
    }
    if (action.call === 'sign_in') this.#now = { program: action.program, with: action.with };
    if (action.call === 'cancel_sign_in') this.step = { phase: 'cancelled' };
    return Promise.resolve({ ok: true, outcome: { outcome: 'sign_in', signIn: this.#now === null ? null : { ...this.#now, ...this.step } } });
  };

  readonly of = (call: Action['call']): Action[] => this.calls.filter((each) => each.call === call);
}
