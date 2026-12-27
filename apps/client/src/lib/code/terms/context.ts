import { getContext, setContext } from 'svelte';
import type { CallResult } from '$lib/agent-threads/live/live.svelte';
import type { Action } from '$lib/agent-threads/live/run';
import type { HubResult } from '$lib/hub/hub';

const HERE = Symbol('terms of the agents of this computer');

/** Lets a start on this computer go on once the terms of `program` are confirmed here. */
export type ConfirmHere = (program: string) => Promise<HubResult<true>>;
type Call = (action: Action) => Promise<CallResult>;

export function provideTermsHere(confirm: ConfirmHere): void {
  setContext(HERE, confirm);
}

/** Wraps the calls to the runner of this computer: a start waits for the terms (THR-234). Under a page that knows no hub nothing waits. */
export function startsAfterTerms(): (call: Call) => Call {
  const confirm = getContext<ConfirmHere | undefined>(HERE);
  return (call) => async (action) => {
    const confirmed = action.call === 'start' ? await confirm?.(action.program) : undefined;
    return confirmed?.ok === false ? { ok: false, words: confirmed.error.message } : call(action);
  };
}
