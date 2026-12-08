import type { HubResult } from '$lib/hub/hub';
import type { MachineWork, MachineWorkCalls } from './api';

/** A change the hub accepted but did not make: the machine never asked it for work. */
export const NOT_CHANGED = 'The hub has no work state of this machine yet, so nothing changed.';

/** The switch "takes work" of one machine: read from the hub, and read again after each change (USE-004). */
export class MachineWorkState {
  phase = $state<'loading' | 'ready' | 'failed'>('loading');
  work = $state<MachineWork | null>(null);
  busy = $state(false);
  /** Why the last read or change failed; `null` after a success. */
  message = $state<string | null>(null);
  readonly #calls: MachineWorkCalls;
  readonly #deviceId: string;

  constructor(calls: MachineWorkCalls, deviceId: string) {
    this.#calls = calls;
    this.#deviceId = deviceId;
  }

  async load(): Promise<void> {
    const result = await this.#calls.read(this.#deviceId);
    if (result.ok) {
      this.work = result.value;
      this.phase = 'ready';
      this.message = null;
    } else {
      if (this.phase === 'loading') this.phase = 'failed';
      this.message = result.error.message;
    }
  }

  setOn(on: boolean): Promise<void> {
    return this.#change(() => this.#calls.setOn(this.#deviceId, on));
  }

  setExcluded(excluded: boolean): Promise<void> {
    return this.#change(() => this.#calls.setExcluded(this.#deviceId, excluded));
  }

  async #change(send: () => Promise<HubResult<boolean>>): Promise<void> {
    if (this.busy) return;
    this.busy = true;
    const result = await send();
    await this.load();
    if (!result.ok) this.message = result.error.message;
    else if (!result.value) this.message = NOT_CHANGED;
    this.busy = false;
  }
}
