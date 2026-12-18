import { RESTART_FAILED_LINE, type Repeat, type UpdateLog } from '../schedule';
import { isIdle, type IdleFacts } from './idle';

/** How often the idle rule looks while an update waits; the restart comes at most this long after the window is idle. */
export const IDLE_LOOK_MS = 60 * 1000;

export interface IdleRestartDeps {
  /** An update is downloaded and waits for the restart. */
  readonly ready: () => boolean;
  /** Reads the facts at the edge; `null` when one could not be read, which is never idle. */
  readonly facts: () => Promise<IdleFacts | null>;
  /** Each look gives what it read, so the banner shows the list of UPD-013. */
  readonly onFacts: (facts: IdleFacts | null) => void;
  /** Ends the app into the update (UPD-003). */
  readonly restart: () => Promise<void>;
  readonly repeat: Repeat;
  readonly now: () => number;
  readonly log: UpdateLog;
}

export interface IdleRestart {
  start(): void;
  /** A look that waits for its facts then does nothing. */
  stop(): void;
  /** One look now; the cadence is not moved. */
  look(): Promise<void>;
}

/**
 * Restarts by itself into a downloaded update when the app is idle (UPD-003, R-895). One look at a time; a look that a
 * stop overtook does not restart; a restart that fails is logged once and the app does not try again by itself, so
 * "Restart to update" stays the one way left.
 */
export function createIdleRestart(deps: IdleRestartDeps): IdleRestart {
  let cancel: (() => void) | null = null;
  let generation = 0;
  let looking = false;
  let restarting = false;

  function stop(): void {
    cancel?.();
    cancel = null;
    generation += 1;
  }

  async function read(): Promise<IdleFacts | null> {
    try {
      return await deps.facts();
    } catch {
      // A fact that could not be read is not idle; the next look reads again.
      return null;
    }
  }

  async function look(): Promise<void> {
    if (cancel === null || looking || restarting || !deps.ready()) return;
    const seen = generation;
    looking = true;
    const facts = await read();
    looking = false;
    if (seen !== generation) return;
    deps.onFacts(facts);
    if (facts === null || !deps.ready() || !isIdle(facts, deps.now())) return;
    restarting = true;
    try {
      await deps.restart();
    } catch {
      deps.log.warn(RESTART_FAILED_LINE);
      stop();
      restarting = false;
    }
  }

  function start(): void {
    if (cancel !== null) return;
    cancel = deps.repeat(() => void look(), IDLE_LOOK_MS);
    void look();
  }

  return { start, stop, look };
}
