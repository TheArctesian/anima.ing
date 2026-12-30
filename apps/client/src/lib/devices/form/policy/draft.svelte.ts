import type { PolicyCalls } from './calls';
import { limitProblem, policyValues, updatePolicyInput, type PolicyValues } from './policy';

export const LOAD_SENTENCE = 'Sessions did not load.';
export const SAVE_SENTENCE = 'Sessions were not saved.';

/** `loading` and `failed` keep the fields disabled and send nothing; `absent`: no hub to ask. */
type PolicyPhase = 'ready' | 'loading' | 'failed' | 'absent';

/** The session limit of one device in the Settings tab (RA-036, F-3). */
export class PolicyDraft {
  values = $state<PolicyValues>({ sessionLimit: '' });
  phase = $state<PolicyPhase>('loading');
  message = $state('');
  /** True from a Retry until the load succeeds, so the button stays mounted and keeps focus meanwhile. */
  retrying = $state(false);
  readonly #deviceId: string;
  readonly #calls: PolicyCalls | null;
  #stored: PolicyValues | null = null;

  constructor(deviceId: string, calls: PolicyCalls | null) {
    this.#deviceId = deviceId;
    this.#calls = calls;
    this.phase = calls === null ? 'absent' : 'loading';
    if (calls !== null) void this.load();
  }

  /** A failure leaves the other fields alone and the policy fields disabled. */
  async load(): Promise<boolean> {
    if (this.#calls === null) return false;
    this.retrying = this.retrying || this.phase === 'failed';
    this.phase = 'loading';
    this.message = '';
    this.#stored = null;
    try {
      const result = await this.#calls.load(this.#deviceId);
      if (result.ok) {
        this.#stored = policyValues(result.value);
        this.values = { ...this.#stored };
        this.phase = 'ready';
        this.retrying = false;
        return true;
      }
    } catch {
      // A throwing hub is the same state as one that refused: the sentence below says it.
    }
    this.phase = 'failed';
    this.message = LOAD_SENTENCE;
    return false;
  }

  /** RA-036: shows the sentence for an unusable limit and answers whether it may be saved. */
  check(): boolean {
    const problem = this.phase === 'ready' ? limitProblem(this.values) : null;
    this.message = problem ?? '';
    return problem === null;
  }

  get changed(): boolean {
    return this.#stored !== null && Object.keys(updatePolicyInput(this.#stored, this.values)).length > 0;
  }

  /** The Settings tab passes the values as they were when the change was made (D17). */
  async save(values: PolicyValues = this.values): Promise<boolean> {
    if (this.#calls === null || this.#stored === null) return true;
    const input = updatePolicyInput(this.#stored, values);
    if (Object.keys(input).length === 0) return true;
    try {
      const result = await this.#calls.save(this.#deviceId, input);
      if (result.ok) {
        this.#stored = policyValues(result.value);
        this.message = '';
        return true;
      }
    } catch {
      // As in `load`.
    }
    this.message = SAVE_SENTENCE;
    return false;
  }
}
