// Whether a person uses this page (HMD-062, SF-239). A page asks the hub for a lot by itself and keeps a socket open, so
// the page says with its requests whether a person is there, and only that keeps a hosted hub's session from its end.

const MINUTE_MS = 60_000;
/** An act counts for the requests of this long after it. */
const THERE_MS = MINUTE_MS;
/** The hub and the gateway write a use at most this often, so more is not said without a request. */
const TELL_MS = MINUTE_MS;
/** Far below the 30 minutes of a session: an entry by the page itself then never makes an unused session longer. */
const UNUSED_MS = 5 * MINUTE_MS;

/** The parts of a browser's event that decide. */
export interface Act {
  readonly type: string;
  readonly isTrusted: boolean;
  readonly screenX?: number;
  readonly screenY?: number;
}

const ACTS = ['pointerdown', 'pointermove', 'keydown', 'wheel', 'touchstart'] as const;

export interface Attendance {
  /** Notes `event`; `tell` runs when a person acted and no request said so for a minute, as in a terminal. */
  saw(event: Act, tell: () => void): void;
  /** What a request that goes now says: a person used the page in the last minute. */
  attended(): boolean;
  /** No person used the page for five minutes. To open it is an act too. */
  unused(at?: number): boolean;
}

export function createAttendance(now: () => number = Date.now): Attendance {
  const opened = now();
  let last: number | null = null;
  let told: number | null = null;
  let pointer: readonly [number | undefined, number | undefined] | null = null;

  /** The one place that decides what is an act. A terminal or a remote desktop that only shows is none. */
  function isAct(event: Act): boolean {
    if (!event.isTrusted) return false;
    if (event.type !== 'pointermove') return true;
    // A browser sends this too when the page changes below a pointer that rests.
    const before = pointer;
    pointer = [event.screenX, event.screenY];
    return before !== null && (before[0] !== pointer[0] || before[1] !== pointer[1]);
  }

  function attended(): boolean {
    const there = last !== null && now() - last <= THERE_MS;
    if (there) told = now();
    return there;
  }

  return {
    saw(event, tell) {
      if (!isAct(event)) return;
      last = now();
      if (told !== null && last - told < TELL_MS) return;
      told = last;
      tell();
    },
    attended,
    unused: (at = now()) => at - (last ?? opened) >= UNUSED_MS,
  };
}

/** Hears the acts before the page's own handlers, which may stop an event. Returns the function that ends it. */
export function hearActs(target: Window, saw: (event: Act) => void): () => void {
  const options = { capture: true, passive: true };
  for (const type of ACTS) target.addEventListener(type, saw, options);
  return () => {
    for (const type of ACTS) target.removeEventListener(type, saw, options);
  };
}
