import { createContext } from 'svelte';
import { read, write } from '$lib/vpn/runtime/preferences';
import type { Extension, ExtensionsApi } from './api';
import { codeWasOn, rememberCode } from './code/remembered';

export type ExtensionsStatus = 'loading' | 'ready' | 'failed';

export interface Refusal {
  readonly key: string;
  readonly message: string;
}

/** EXT-001: `shown` lays a change on its way over the hub's list so a control moves at once. */
export class ExtensionsStore {
  status = $state<ExtensionsStatus>('loading');
  loadProblem = $state('');
  refusal = $state.raw<Refusal | null>(null);
  #all = $state.raw<readonly Extension[]>([]);
  #pending = $state.raw<Readonly<Record<string, boolean>>>({});

  readonly shown = $derived(this.#all.map((each) => ({ ...each, on: this.#pending[each.key] ?? each.on })));

  #codeWas = $state(true);
  /** EXT-023: off only when the hub said so. A hub that did not answer, or that is too old to list Code, hides nothing. */
  readonly codeOn = $derived(this.shown.find((each) => each.key === 'code')?.on ?? (this.status === 'ready' || this.#codeWas));

  /** EXT-025: a hub that did not answer, or that is too old to list it, hides nothing: voice control runs on the Mac. */
  readonly voiceOn = $derived(this.shown.find((each) => each.key === 'voice')?.on ?? this.status !== 'loading');
  /** The hub itself said off; a change on its way does not count, because it ends the listening of this Mac. */
  readonly voiceSetOff = $derived(this.#all.some((each) => each.key === 'voice' && !each.on));

  vpnOn = $state(false);
  sessionOnly = $state(false);

  constructor(private readonly api: ExtensionsApi, private readonly origin?: string) {
    this.#codeWas = codeWasOn(origin);
    if (origin) this.vpnOn = read(origin, '.extension') === 'on';
  }

  // Desktop navigation only. Never change an active tunnel or an order.
  setVpn(on: boolean): void {
    this.vpnOn = on;
    const value = on ? 'on' : 'off';
    if (this.origin) write(this.origin, '.extension', value);
    this.sessionOnly = !this.origin || read(this.origin, '.extension') !== value;
  }

  /** The hub's list with no change laid over it; EXT-011 asks about what is on now. */
  get settled(): readonly Extension[] {
    return this.#all;
  }

  /** Whether `key` is on; false until the list is read (EXT-002). */
  isOn(key: string): boolean {
    return this.shown.some((each) => each.key === key && each.on);
  }

  async load(): Promise<void> {
    const result = await this.api.list();
    if (result.ok) {
      this.#all = result.value;
      this.loadProblem = '';
      this.status = 'ready';
      rememberCode(this.origin, this.codeOn);
    } else {
      this.loadProblem = result.error.message;
      this.status = 'failed';
    }
  }

  async ensureLoaded(): Promise<void> {
    if (this.status !== 'ready') await this.load();
  }

  async set(key: string, on: boolean): Promise<void> {
    this.refusal = null;
    this.#pending = { ...this.#pending, [key]: on };
    const result = await this.api.set(key, on);
    if (result.ok) {
      this.#all = this.#all.map((each) => result.value.find((changed) => changed.key === each.key) ?? each);
    } else {
      this.refusal = { key, message: result.error.message };
    }
    this.#pending = Object.fromEntries(Object.entries(this.#pending).filter(([pending]) => pending !== key));
    // What the other rows need changes with this one (EXT-012).
    if (result.ok) await this.load();
  }
}

const [getExtensions, setExtensions] = createContext<ExtensionsStore>();

export function provideExtensions(store: ExtensionsStore): void {
  setExtensions(store);
}

export function useExtensions(): ExtensionsStore {
  return getExtensions();
}
