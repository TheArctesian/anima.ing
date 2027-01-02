import type { Arrival, Visit } from '../bots/runner/own/visit';
import type { CallResult } from '$lib/agent-threads/live/live.svelte';
import type { Action } from '$lib/agent-threads/live/run';
import { isSignInEnd, type ProviderKey, type SignIn, type SignInProgram, type SignInWith } from '$lib/agent-threads/live/wire/sign-in';

const LOOK_AGAIN_MS = 700;
const GONE = 'The sign-in is gone. Start it again.';

/** One sign-in to a program of this computer (THR-358). The program makes and keeps it; the page and the code live only here. */
export class LocalSignIn {
  now = $state.raw<SignIn | null>(null);
  /** Null until the click reached the page of the vendor, or could not. */
  arrival = $state.raw<Arrival | null>(null);
  /** The words of the runner when it refused, or when it did not answer. */
  problem = $state<string | null>(null);
  #busy = $state(false);
  readonly open = $derived(this.#busy || (this.now !== null && !isSignInEnd(this.now.phase)));
  /** The call that starts the sign-in, until the runner answered it. */
  #starts: Promise<void> = Promise.resolve();
  #visit: Visit | null = null;
  #attempt = 0;
  #timer: ReturnType<typeof setTimeout> | undefined;

  constructor(
    private readonly call: (action: Action) => Promise<CallResult>,
    private readonly signedIn: (program: SignInProgram) => void = () => undefined,
  ) {}

  /** `visit` is made inside the click. `again`: also when the program is signed in. */
  async start(program: SignInProgram, way: SignInWith, visit: Visit, again = false): Promise<void> {
    if (this.open) {
      visit.leave();
      return;
    }
    this.#visit = visit;
    await this.#begin({ call: 'sign_in', program, with: way, ...(again ? { again: true as const } : {}) });
  }

  /** The key goes to the runner one time; nothing here keeps it. */
  async save(way: ProviderKey, key: string): Promise<void> {
    if (!this.open) await this.#begin({ call: 'sign_in', program: 'opencode', with: way, key });
  }

  /** The runner gets the cancel after the start, so a key that is on its way never stays unseen. */
  async cancel(): Promise<void> {
    await this.#starts;
    if (!this.open) return;
    this.#attempt += 1;
    clearTimeout(this.#timer);
    await this.#ask(this.#attempt, { call: 'cancel_sign_in' });
  }

  /** The person copied the code with a button. */
  copied(): void {
    if (this.arrival !== null) this.arrival = { ...this.arrival, copied: true };
  }

  /** The view is gone. The sign-in goes on, because the person can be at the page of the vendor. */
  leave(): void {
    this.#attempt += 1;
    clearTimeout(this.#timer);
    this.#visit?.leave();
    this.#visit = null;
  }

  /** A view that opens shows a sign-in that still runs. */
  async resume(program: SignInProgram): Promise<void> {
    if (this.open) return;
    const attempt = this.#attempt;
    const result = await this.call({ call: 'sign_in_state' });
    if (attempt !== this.#attempt || !result.ok || result.outcome.outcome !== 'sign_in') return;
    const found = result.outcome.signIn;
    if (found?.program !== program || isSignInEnd(found.phase)) return;
    this.#attempt += 1;
    this.#take(found);
  }

  async #begin(action: Action): Promise<void> {
    this.now = null;
    this.problem = null;
    this.arrival = null;
    this.#busy = true;
    this.#attempt += 1;
    this.#starts = this.#ask(this.#attempt, action);
    await this.#starts;
    this.#busy = false;
  }

  async #ask(attempt: number, action: Action): Promise<void> {
    const result = await this.call(action);
    if (attempt !== this.#attempt) return;
    if (!result.ok) this.#stop(result.words);
    else if (result.outcome.outcome !== 'sign_in' || result.outcome.signIn === null) this.#stop(GONE);
    else this.#take(result.outcome.signIn);
  }

  #stop(words: string): void {
    this.now = null;
    this.problem = words;
    this.#visit?.leave();
    this.#visit = null;
  }

  #take(next: SignIn): void {
    const attempt = this.#attempt;
    const before = this.now?.phase;
    this.now = next;
    if (next.phase === 'waiting' && before !== 'waiting') this.#arrive(next.page, next.code);
    if (isSignInEnd(next.phase)) {
      this.#visit?.leave();
      this.#visit = null;
      if (next.phase === 'signed_in' || next.phase === 'already_signed_in') this.signedIn(next.program);
      return;
    }
    this.#timer = setTimeout(() => void this.#ask(attempt, { call: 'sign_in_state' }), LOOK_AGAIN_MS);
  }

  #arrive(url: string, code: string | null): void {
    const attempt = this.#attempt;
    const visit = this.#visit;
    this.#visit = null;
    if (visit === null) this.arrival = { copied: false, opened: false };
    else void visit.arrive({ url, code }).then((arrival) => { if (attempt === this.#attempt) this.arrival = arrival; });
  }
}
