import { vendorPage } from '$lib/code/nodes/login-event';
import type { AgentThreadLaunchProgram, hubSignInApi, HubSignInStep } from '../../api';
import type { Arrival, Visit } from './visit';

type Phase = 'idle' | 'starting' | 'installing' | 'challenge' | 'checking' | 'succeeded' | 'failed' | 'expired' | 'cancelled';

const PHASES: Readonly<Record<HubSignInStep['state'], Phase>> = {
  STARTING: 'starting', INSTALLING: 'installing', CHALLENGE: 'challenge', CHECKING: 'checking',
  SUCCEEDED: 'succeeded', FAILED: 'failed', EXPIRED: 'expired', CANCELLED: 'cancelled',
};
const OPEN: readonly Phase[] = ['starting', 'installing', 'challenge', 'checking'];
const CODE = /^[A-Za-z0-9_.~#-]{1,1024}$/;
/** The page of Anthropic shows its code and its state in one text. Any other paste waits for the button. */
const WHOLE_CODE = /^[A-Za-z0-9_.~-]{16,}#[A-Za-z0-9_.~-]{16,}$/;

/** What the person does at the vendor: the page to open, and the code to enter there when the program shows one. */
export interface Challenge {
  readonly url: string;
  readonly code: string | null;
}

/** One sign-in of the hub itself to a program (IT-3, K12 Section 8.4). The codes live only here, and only while it is open. */
export class OwnSignIn {
  phase = $state<Phase>('idle');
  challenge = $state.raw<Challenge | null>(null);
  /** Null until the click reached the page of the vendor, or could not. */
  arrival = $state.raw<Arrival | null>(null);
  /** The words of the hub when it refused the start. */
  problem = $state<string | null>(null);
  readonly open = $derived(OPEN.includes(this.phase));
  #session = '';
  #attempt = 0;
  #stop: (() => void) | null = null;
  #visit: Visit | null = null;

  constructor(
    private readonly api: ReturnType<typeof hubSignInApi>,
    private readonly program: AgentThreadLaunchProgram,
    private readonly signedIn: () => void,
  ) {}

  /** `visit` is made inside the click that starts the sign-in. */
  start(visit: Visit | null = null): void {
    if (this.open) {
      visit?.leave();
      return;
    }
    this.#visit = visit;
    this.problem = null;
    this.phase = 'starting';
    this.#attempt += 1;
    const attempt = this.#attempt;
    const current = (act: () => void) => { if (attempt === this.#attempt) act(); };
    const stop = this.api.start(this.program, {
      next: (step) => { current(() => { this.#receive(step); }); },
      error: (error) => { current(() => { this.#end('failed'); this.problem = refusal(error); }); },
      complete: () => { current(() => { this.#end('failed'); }); },
    });
    if (attempt === this.#attempt) this.#stop = stop;
    else stop();
  }

  /** Ends the sign-in at the hub too: the hub follows its reader. */
  cancel(): void {
    if (this.open) this.#end('cancelled');
  }

  /** The person copied the code with a button. */
  copied(): void {
    if (this.arrival !== null) this.arrival = { ...this.arrival, copied: true };
  }

  takes(code: string): boolean {
    return CODE.test(code.trim());
  }

  /** A paste that is the whole code of the vendor, so it needs no button. */
  recognises(code: string): boolean {
    return WHOLE_CODE.test(code.trim());
  }

  async reply(code: string): Promise<void> {
    if (this.phase !== 'challenge' || !this.takes(code)) return;
    const attempt = this.#attempt;
    const session = this.#session;
    this.challenge = null;
    this.phase = 'checking';
    const result = await this.api.reply(session, code.trim());
    if (attempt !== this.#attempt || (result.ok && result.value)) return;
    this.#end('failed');
    if (!result.ok) this.problem = refusal(result.error);
  }

  #receive(step: HubSignInStep): void {
    const phase = PHASES[step.state];
    if (!OPEN.includes(phase)) {
      this.#end(phase);
      if (phase === 'succeeded') this.signedIn();
      return;
    }
    this.#session = step.session;
    if (phase === 'challenge') {
      if (step.url === null || !vendorPage(step.url, this.program)) {
        this.#end('failed');
        this.problem = 'The hub sent an address that is not the page of the vendor. The sign-in is ended.';
        return;
      }
      this.#show({ url: step.url, code: step.code });
    } else this.challenge = null;
    if (phase === 'installing') this.#visit?.wait();
    this.phase = phase;
  }

  #show(challenge: Challenge): void {
    this.challenge = challenge;
    this.arrival = null;
    const attempt = this.#attempt;
    const visit = this.#visit;
    this.#visit = null;
    if (visit === null) this.arrival = { copied: false, opened: false };
    else void visit.arrive(challenge).then((arrival) => { if (attempt === this.#attempt) this.arrival = arrival; });
  }

  #end(phase: Phase): void {
    this.#attempt += 1;
    this.#visit?.leave();
    this.#visit = null;
    this.arrival = null;
    const stop = this.#stop;
    this.#stop = null;
    this.challenge = null;
    this.#session = '';
    this.phase = phase;
    stop?.();
  }
}

function refusal(error: { code: string; message: string }): string {
  if (error.code === 'unserved') return 'This hub cannot sign in by itself yet. Update the hub, or copy a sign-in from a computer.';
  if (error.code === 'FORBIDDEN') return 'The hub refused this. Only you may do it, signed in to this app or a browser.';
  return error.message;
}
