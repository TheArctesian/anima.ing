import { backoffDelay } from '$lib/hub/hub';
import type { SessionEnding } from '../../ending';
import { canRetry, MOST_TRIES, RECONNECT_BACKOFF, SETTLE_MS, type StartRefusal } from './retry';

/** While a try is due and may not start, the gate is read again this often: the link of a phone sends no event. */
export const GATE_POLL_MS = 1000;

/** The stages of a session as the tries read them (`Stage` of `../session.svelte`). */
export type SeenStage =
  | { readonly kind: 'starting' }
  | { readonly kind: 'open'; readonly connected: boolean }
  | { readonly kind: 'ending' }
  | { readonly kind: 'ended'; readonly ending: SessionEnding; readonly refusal?: StartRefusal | undefined };

export interface Timer {
  set(callback: () => void, ms: number): unknown;
  clear(handle: unknown): void;
}

/** What the tab shows of the tries. */
export interface Tries {
  /** A try is due or runs: the tab says "Reconnecting" (RA-054). */
  readonly reconnecting: boolean;
  /** The try that runs, or the next one, from 1 to `MOST_TRIES`; 0 when no try is due. */
  readonly attempt: number;
  /** The last tries stopped after `MOST_TRIES` of them; the Reconnect button of RA-007 is the way on. */
  readonly gaveUp: boolean;
}

export interface SeriesParts {
  readonly timer: Timer;
  readonly now: () => number;
  readonly random: () => number;
  /** Whether a try may start now: the page and the pane are shown, the system has a network, and a phone's link is Up. */
  readonly gate: () => boolean | Promise<boolean>;
  /** Starts a try: a new connection with a new single-use ticket (K4 §1). */
  readonly retry: () => void;
  readonly onchange: (tries: Tries) => void;
}

type Phase = 'idle' | 'waiting' | 'due' | 'trying';

export const NO_TRIES: Tries = { reconnecting: false, attempt: 0, gaveUp: false };

/**
 * The tries after one drop (RA-054, RA-060): only a session that was ready starts them, and only after an end that
 * can be retried; each later end decides again. A trigger starts the due try at once, within the same limit.
 */
export class ReconnectSeries {
  readonly #parts: SeriesParts;
  #phase: Phase = 'idle';
  #handle: unknown;
  #seen: SeenStage | undefined;
  #tries = 0;
  #active = false;
  #gaveUp = false;
  #wasReady = false;
  #droppedAt: number | undefined;
  #checking = false;
  #stopped = false;

  constructor(parts: SeriesParts) {
    this.#parts = parts;
  }

  /** Each stage of the connection, in order; a stage seen twice is read once. */
  see(stage: SeenStage): void {
    if (stage === this.#seen || this.#stopped) return;
    this.#seen = stage;
    if (stage.kind === 'starting') this.#started();
    else if (stage.kind === 'open') this.#opened(stage.connected);
    else if (stage.kind === 'ending') this.#droppedAt ??= this.#parts.now();
    else this.#ended(stage.ending, stage.refusal);
    this.#tell();
  }

  /** The system is online again, the tab is shown again, or a phone's link is Up: a due try starts at once (RA-060). */
  trigger(): void {
    if (this.#phase !== 'waiting' && this.#phase !== 'due') return;
    this.#clear();
    this.#due();
  }

  /** The tab went: no try starts after this. */
  stop(): void {
    this.#stopped = true;
    this.#clear();
  }

  #started(): void {
    this.#clear();
    this.#wasReady = false;
    this.#gaveUp = false;
    if (!this.#active) return;
    this.#tries += 1;
    this.#phase = 'trying';
  }

  #opened(connected: boolean): void {
    if (!connected) return;
    this.#wasReady = true;
    this.#droppedAt = undefined;
    this.#active = false;
    this.#tries = 0;
    this.#phase = 'idle';
  }

  #ended(ending: SessionEnding, refusal: StartRefusal | undefined): void {
    this.#clear();
    const retry = canRetry(ending, refusal);
    if (!this.#active && this.#wasReady && retry) {
      this.#active = true;
      this.#tries = 0;
    } else if (this.#active && (!retry || this.#tries >= MOST_TRIES)) {
      this.#active = false;
      this.#gaveUp = retry;
    }
    if (this.#active) this.#wait();
    else this.#phase = 'idle';
  }

  #wait(): void {
    const { now, random, timer } = this.#parts;
    const settle = this.#tries === 0 ? Math.max(0, SETTLE_MS - (now() - (this.#droppedAt ?? now()))) : 0;
    const delay = settle + backoffDelay(RECONNECT_BACKOFF, this.#tries, random());
    this.#phase = 'waiting';
    this.#handle = timer.set(() => {
      this.#handle = undefined;
      this.#due();
    }, delay);
  }

  /** The try is due: it starts when the gate is open, else the gate is read again later or at the next trigger. */
  #due(): void {
    this.#phase = 'due';
    if (this.#checking) return;
    this.#checking = true;
    void Promise.resolve(this.#parts.gate()).then((open) => {
      this.#checking = false;
      if (this.#phase !== 'due' || this.#stopped || !this.#active) return;
      if (open) {
        this.#parts.retry();
        return;
      }
      this.#handle = this.#parts.timer.set(() => {
        this.#handle = undefined;
        if (this.#phase === 'due') this.#due();
      }, GATE_POLL_MS);
    });
  }

  #clear(): void {
    if (this.#handle !== undefined) this.#parts.timer.clear(this.#handle);
    this.#handle = undefined;
  }

  #tell(): void {
    const reconnecting = this.#active && this.#phase !== 'idle';
    const attempt = !reconnecting ? 0 : this.#phase === 'trying' ? this.#tries : this.#tries + 1;
    this.#parts.onchange({ reconnecting, attempt, gaveUp: this.#gaveUp });
  }
}

/** The line of the tries under the steps (RA-054); fixed text. */
export function triesNote(tries: Tries): string | undefined {
  if (tries.reconnecting) return `Reconnecting: try ${String(tries.attempt)} of ${String(MOST_TRIES)}`;
  return tries.gaveUp ? `Not connected after ${String(MOST_TRIES)} tries` : undefined;
}
