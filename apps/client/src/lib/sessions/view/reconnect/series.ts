import { backoffDelay } from '$lib/hub/hub';
import type { SessionEnding } from '../../ending';
import { canRetry, RECONNECT_BACKOFF, SETTLE_MS, TRY_WINDOW_MS, type StartRefusal } from './retry';

/** While a try is due and may not start, the gate is read again this often: the link of a phone sends no event. */
export const GATE_POLL_MS = 1000;

const SECOND_MS = 1000;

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
  /** The whole seconds that are left of the window of the tries, rounded up; 0 when no try is due. */
  readonly secondsLeft: number;
  /** The tries stopped at the end of `TRY_WINDOW_MS`; the Reconnect button of RA-007 is the way on. */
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

export const NO_TRIES: Tries = { reconnecting: false, secondsLeft: 0, gaveUp: false };

/**
 * The time of the tries after one drop. It runs only while a try can start: it stops while a due try waits for the
 * gate (no network, a hidden page or pane, a phone's link that is not Up), and runs again when that try starts.
 */
class TryWindow {
  #used = 0;
  #since: number | undefined;

  open(at: number): void {
    this.#used = 0;
    this.#since = at;
  }

  pause(at: number): void {
    if (this.#since === undefined) return;
    this.#used += at - this.#since;
    this.#since = undefined;
  }

  run(at: number): void {
    this.#since ??= at;
  }

  get running(): boolean {
    return this.#since !== undefined;
  }

  left(at: number): number {
    const used = this.#used + (this.#since === undefined ? 0 : at - this.#since);
    return Math.max(0, TRY_WINDOW_MS - used);
  }
}

/**
 * The tries after one drop (RA-054, RA-060): only a session that was ready starts them, and only after an end that
 * can be retried; each later end decides again. They go on until `TRY_WINDOW_MS` of the window are used; the last try
 * starts when the window ends. A trigger starts the due try at once, within the same window.
 */
export class ReconnectSeries {
  readonly #parts: SeriesParts;
  readonly #window = new TryWindow();
  #phase: Phase = 'idle';
  #handle: unknown;
  #tick: unknown;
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
    this.#stopTicking();
  }

  #started(): void {
    this.#clear();
    this.#wasReady = false;
    this.#gaveUp = false;
    if (!this.#active) return;
    this.#window.run(this.#parts.now());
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
    const now = this.#parts.now();
    if (!this.#active && this.#wasReady && retry) {
      this.#active = true;
      this.#tries = 0;
      this.#window.open(this.#droppedAt ?? now);
    } else if (this.#active && (!retry || this.#window.left(now) === 0)) {
      this.#active = false;
      this.#gaveUp = retry;
    }
    if (this.#active) this.#wait();
    else this.#phase = 'idle';
  }

  /** The next try waits its step of the back-off, but never past the end of the window. */
  #wait(): void {
    const { now, random, timer } = this.#parts;
    const at = now();
    const settle = this.#tries === 0 ? Math.max(0, SETTLE_MS - (at - (this.#droppedAt ?? at))) : 0;
    const delay = Math.min(settle + backoffDelay(RECONNECT_BACKOFF, this.#tries, random()), this.#window.left(at));
    this.#phase = 'waiting';
    this.#handle = timer.set(() => {
      this.#handle = undefined;
      this.#due();
    }, delay);
  }

  /** The try is due: it starts when the gate is open, else the window stops and the gate is read again later. */
  #due(): void {
    this.#phase = 'due';
    if (this.#checking) return;
    this.#checking = true;
    void Promise.resolve(this.#parts.gate()).then((open) => {
      this.#checking = false;
      if (this.#phase !== 'due' || this.#stopped || !this.#active) return;
      if (open) {
        this.#window.run(this.#parts.now());
        this.#parts.retry();
        return;
      }
      if (this.#window.running) {
        this.#window.pause(this.#parts.now());
        this.#tell();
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

  #stopTicking(): void {
    if (this.#tick !== undefined) this.#parts.timer.clear(this.#tick);
    this.#tick = undefined;
  }

  /** Tells the tries, and again each time the whole seconds left change while the window runs. */
  #tell(): void {
    const reconnecting = this.#active && this.#phase !== 'idle';
    const left = reconnecting ? this.#window.left(this.#parts.now()) : 0;
    this.#parts.onchange({ reconnecting, secondsLeft: Math.ceil(left / SECOND_MS), gaveUp: this.#gaveUp });
    this.#stopTicking();
    if (!reconnecting || !this.#window.running || left === 0 || this.#stopped) return;
    this.#tick = this.#parts.timer.set(() => {
      this.#tick = undefined;
      this.#tell();
    }, left % SECOND_MS || SECOND_MS);
  }
}

/** The line of the tries under the steps (RA-054); fixed text. */
export function triesNote(tries: Tries): string | undefined {
  if (tries.reconnecting) return `Reconnecting: ${String(tries.secondsLeft)} s left`;
  return tries.gaveUp ? `Not connected after ${String(TRY_WINDOW_MS / 60_000)} minutes of tries` : undefined;
}
