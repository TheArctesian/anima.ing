/** The messages between the windows and tabs of the client on one origin. */
export interface ClaimBus {
  post(message: unknown): void;
  /** Hears the messages of the other windows; the function it returns stops. */
  listen(heard: (message: unknown) => void): () => void;
}

interface Claim {
  readonly type: 'claim';
  /** The window that opened the session; a window never hears its own claims. */
  readonly window: string;
  readonly session: string;
}

function isClaim(message: unknown): message is Claim {
  if (typeof message !== 'object' || message === null) return false;
  const { type, window, session } = message as Record<string, unknown>;
  return type === 'claim' && typeof window === 'string' && typeof session === 'string';
}

export interface HeldSession {
  /** This window opens the session now: each other window that holds it gives it up. */
  claim(): void;
  /** The tab went: it hears no more claims. */
  release(): void;
}

/**
 * The display sessions that the tabs of this window hold, and the claims of newer windows on them (RA-060). Two tabs
 * of one window never take a session from each other: the claims of a window go to the other windows only.
 */
export class WindowClaims {
  readonly #bus: ClaimBus;
  readonly #window: string;
  readonly #held = new Set<{ readonly session: string; readonly onclaimed: () => void }>();
  #stop: (() => void) | undefined;

  constructor(bus: ClaimBus, window: string) {
    this.#bus = bus;
    this.#window = window;
  }

  /** `session` names a session of a device, the same in each window (for example its device and protocol). */
  hold(session: string, onclaimed: () => void): HeldSession {
    const entry = { session, onclaimed };
    this.#held.add(entry);
    this.#stop ??= this.#bus.listen((message) => {
      this.#heard(message);
    });
    return {
      claim: () => {
        const claim: Claim = { type: 'claim', window: this.#window, session };
        this.#bus.post(claim);
      },
      release: () => {
        this.#held.delete(entry);
        if (this.#held.size > 0) return;
        this.#stop?.();
        this.#stop = undefined;
      },
    };
  }

  #heard(message: unknown): void {
    if (!isClaim(message) || message.window === this.#window) return;
    for (const entry of [...this.#held]) if (entry.session === message.session) entry.onclaimed();
  }
}

const CHANNEL = 'anima.sessions';
let browserClaims: WindowClaims | undefined;

function channelBus(channel: BroadcastChannel): ClaimBus {
  return {
    post: (message) => {
      channel.postMessage(message);
    },
    listen: (heard) => {
      const listener = (event: MessageEvent) => {
        heard(event.data);
      };
      channel.addEventListener('message', listener);
      return () => {
        channel.removeEventListener('message', listener);
      };
    },
  };
}

/** Not a secret: it only tells this window's claims from those of the others. `randomUUID` needs HTTPS; this does not. */
function windowName(): string {
  return [...crypto.getRandomValues(new Uint8Array(16))].map((byte) => byte.toString(16).padStart(2, '0')).join('');
}

/** The claims of this window, on one `BroadcastChannel` for the window; none where the browser has no such channel. */
export function windowClaims(): WindowClaims | undefined {
  if (typeof BroadcastChannel !== 'function') return undefined;
  browserClaims ??= new WindowClaims(channelBus(new BroadcastChannel(CHANNEL)), windowName());
  return browserClaims;
}
