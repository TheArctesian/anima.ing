import { vendorPage } from '$lib/code/nodes/login-event';
import type { AgentThreadLaunchProgram, hubSignInApi, HubSignInStep } from '../../api';

type Phase = 'idle' | 'starting' | 'installing' | 'challenge' | 'checking' | 'succeeded' | 'failed' | 'expired' | 'cancelled';

const PHASES: Readonly<Record<HubSignInStep['state'], Phase>> = {
  STARTING: 'starting', INSTALLING: 'installing', CHALLENGE: 'challenge', CHECKING: 'checking',
  SUCCEEDED: 'succeeded', FAILED: 'failed', EXPIRED: 'expired', CANCELLED: 'cancelled',
};
const OPEN: readonly Phase[] = ['starting', 'installing', 'challenge', 'checking'];
const CODE = /^[A-Za-z0-9_.~#-]{1,1024}$/;

/** What the person does at the vendor: the page to open, and the code to enter there when the program shows one. */
export interface Challenge {
  readonly url: string;
  readonly code: string | null;
}

/** One sign-in of the hub itself to a program (IT-3, K12 Section 8.4). The codes live only here, and only while it is open. */
export class OwnSignIn {
  phase = $state<Phase>('idle');
  challenge = $state.raw<Challenge | null>(null);
  /** The words of the hub when it refused the start. */
  problem = $state<string | null>(null);
  readonly open = $derived(OPEN.includes(this.phase));
  #session = '';
  #attempt = 0;
  #stop: (() => void) | null = null;

  constructor(
    private readonly api: ReturnType<typeof hubSignInApi>,
    private readonly program: AgentThreadLaunchProgram,
    private readonly signedIn: () => void,
  ) {}

  start(): void {
    if (this.open) return;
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

  takes(code: string): boolean {
    return CODE.test(code.trim());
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
      this.challenge = { url: step.url, code: step.code };
    } else this.challenge = null;
    this.phase = phase;
  }

  #end(phase: Phase): void {
    this.#attempt += 1;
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
