import type { Area, ScreenEvent, ScreenMessage, ScreenShell } from '$lib/desktop/remote-display/remote-display';
import type { SocketConstructor } from '../state';
import Guacamole from '../vendor/guacamole.js';
import { outgoing } from './outgoing';

/** The codes of a browser's socket: closed by this side, and lost without a close. */
const CLOSED_HERE = 1000;
const LOST = 1006;

/** The native picture of one session, as the view places it. */
export interface NativeScreen {
  /** No frame hides the picture. */
  place(frame: Area | undefined, holes: readonly Area[]): void;
}

export interface ScreenHooks {
  /** The gateway signed in; from now on the device's own bytes come. */
  readonly onpassed: () => void;
  /** The first picture is on the screen. */
  readonly onpicture: () => void;
}

/** Sends in order, one call at a time: two calls to the shell can overtake each other, and keys must not. */
function sender(shell: ScreenShell, id: number) {
  let waiting: ScreenMessage[] = [];
  let sending = false;
  const next = async () => {
    if (sending) return;
    sending = true;
    while (waiting.length > 0) {
      const batch = waiting;
      waiting = [];
      // A message that did not go is not sent again; a lost tunnel tells its own end.
      await shell.send(id, batch).catch(() => undefined);
    }
    sending = false;
  };
  return (message: ScreenMessage) => {
    waiting.push(message);
    void next();
  };
}

/** What a socket shares with the picture of its session. */
interface Session {
  readonly id: number;
  readonly shell: ScreenShell;
  readonly hooks: ScreenHooks;
  closed: boolean;
}

/**
 * A WebSocket for the Guacamole tunnel whose connection the native screen holds. Text messages reach the page as
 * always, so prompts, pings and errors work; the picture does not. The first picture is told to the client as a frame.
 */
class ScreenSocket extends EventTarget {
  static readonly CONNECTING = 0;
  static readonly OPEN = 1;
  static readonly CLOSING = 2;
  static readonly CLOSED = 3;
  readyState: number = ScreenSocket.CONNECTING;
  readonly bufferedAmount = 0;
  onopen: ((event: Event) => void) | null = null;
  onmessage: ((event: MessageEvent) => void) | null = null;
  onclose: ((event: CloseEvent) => void) | null = null;
  onerror: ((event: Event) => void) | null = null;
  readonly #session: Session;
  readonly #send: (text: string) => void;
  #pictured = false;

  constructor(url: string | URL, session: Session) {
    super();
    this.#session = session;
    const { shell, id } = session;
    this.#send = outgoing(sender(shell, id));
    shell.open(id, String(url), (event) => { this.#hear(event); }).catch(() => { this.#closed(LOST); });
  }

  send(text: string): void {
    if (this.readyState === ScreenSocket.OPEN) this.#send(text);
  }

  close(): void {
    if (this.readyState >= ScreenSocket.CLOSING) return;
    this.readyState = ScreenSocket.CLOSING;
    queueMicrotask(() => { this.#closed(CLOSED_HERE); });
  }

  #hear(event: ScreenEvent): void {
    if (this.readyState === ScreenSocket.CLOSED) return;
    if (event.kind === 'opened') {
      this.readyState = ScreenSocket.OPEN;
      this.onopen?.(new Event('open'));
    } else if (event.kind === 'text') this.#message(event.text);
    else if (event.kind === 'passed') this.#session.hooks.onpassed();
    else if (event.kind === 'copied') this.#copied(event.text);
    else if (event.kind === 'closed') this.#closed(event.code);
    else if (!this.#pictured) {
      this.#pictured = true;
      this.#session.hooks.onpicture();
      // The client counts as connected from its first frame.
      this.#instruct('sync', Date.now());
    }
  }

  #instruct(...elements: (string | number)[]): void {
    this.#message(Guacamole.Parser.toInstruction(elements));
  }

  /** The device's copy, as the gateway of a drawn session sends it, so the rules of the view hold for it (RA-033). */
  #copied(text: string): void {
    const bytes = Array.from(new TextEncoder().encode(text), (byte) => String.fromCharCode(byte)).join('');
    this.#instruct('clipboard', 0, 'text/plain');
    this.#instruct('blob', 0, btoa(bytes));
    this.#instruct('end', 0);
  }

  #message(data: string): void {
    const event = new MessageEvent('message', { data });
    this.dispatchEvent(event);
    this.onmessage?.(event);
  }

  #closed(code: number): void {
    if (this.readyState === ScreenSocket.CLOSED) return;
    this.readyState = ScreenSocket.CLOSED;
    this.#session.closed = true;
    this.#session.shell.close(this.#session.id).catch(() => undefined);
    const event = new CloseEvent('close', { code });
    this.dispatchEvent(event);
    this.onclose?.(event);
  }
}

let lastId = 0;

/** The picture of one session, and the socket that the tunnel of the session opens. */
export function nativeScreen(shell: ScreenShell, hooks: ScreenHooks): { readonly screen: NativeScreen; readonly WebSocket: SocketConstructor } {
  const session: Session = { id: ++lastId, shell, hooks, closed: false };
  const SessionSocket = class extends ScreenSocket {
    constructor(url: string | URL) {
      super(url, session);
    }
  };
  const screen: NativeScreen = {
    place: (frame, holes) => {
      if (!session.closed) shell.place(session.id, frame, holes).catch(() => undefined);
    },
  };
  return { screen, WebSocket: SessionSocket as unknown as SocketConstructor };
}
