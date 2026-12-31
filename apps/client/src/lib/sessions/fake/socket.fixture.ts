// The hub's side of one WebSocket, driven by hand: the shell that the files, terminal and tunnel fakes share. No vitest import here.
import type { SocketConstructor } from '../tunnel/state';

interface CloseEvent {
  code: number;
  reason: string;
  wasClean: boolean;
}

type CloseListener = (event: CloseEvent) => void;
type MessageListener<Incoming> = (event: { data: Incoming }) => void;

export class FakeSocket<Frame = string, Incoming = string> {
  static readonly CONNECTING = 0;
  static readonly OPEN = 1;
  static readonly CLOSING = 2;
  static readonly CLOSED = 3;

  static reset<T>(this: { made: T[] }): void {
    this.made = [];
  }

  static latest<T>(this: { made: T[]; name: string }): T {
    const socket = this.made.at(-1);
    if (socket === undefined) throw new Error(`no ${this.name} was made`);
    return socket;
  }

  readyState = FakeSocket.CONNECTING;
  binaryType: BinaryType = 'blob';
  bufferedAmount = 0;
  readonly frames: Frame[] = [];
  closedByClient: number | undefined;
  onopen: ((event: unknown) => void) | null = null;
  onclose: CloseListener | null = null;
  onerror: ((event: unknown) => void) | null = null;
  onmessage: ((event: { data: Incoming }) => void) | null = null;
  private readonly closeListeners: CloseListener[] = [];
  private readonly messageListeners: MessageListener<Incoming>[] = [];

  /** Each protocol fake declares its own `static made`, so the fakes never see each other's sockets. */
  constructor(
    readonly url: string,
    readonly protocol?: string | string[],
  ) {
    (new.target as unknown as { made: unknown[] }).made.push(this);
  }

  addEventListener(type: 'close', listener: CloseListener): void;
  addEventListener(type: 'message', listener: MessageListener<Incoming>): void;
  addEventListener(type: string, listener: CloseListener | MessageListener<Incoming>): void {
    if (type === 'close') this.closeListeners.push(listener as CloseListener);
    if (type === 'message') this.messageListeners.push(listener as MessageListener<Incoming>);
  }

  /** Each message from the hub reaches `onmessage`, then the listeners, as a browser's socket does. */
  protected deliver(data: Incoming): void {
    this.onmessage?.({ data });
    for (const listener of this.messageListeners) listener({ data });
  }

  send(frame: Frame): void {
    this.frames.push(frame);
  }

  /** The JSON frames the client sent. */
  messages(): Record<string, unknown>[] {
    return this.frames.filter((frame): frame is Frame & string => typeof frame === 'string').map((text) => JSON.parse(text) as Record<string, unknown>);
  }

  /** The client closes; the hub answers the close handshake with the same code on the next microtask. */
  close(code = 1000): void {
    if (this.readyState >= FakeSocket.CLOSING) return;
    this.readyState = FakeSocket.CLOSING;
    this.closedByClient = code;
    queueMicrotask(() => {
      this.closeWith(code);
    });
  }

  /** The upgrade succeeds. */
  open(): void {
    this.readyState = FakeSocket.OPEN;
    this.onopen?.({});
  }

  /** The hub closes the socket with `code`; 1006 before `open` is a refused upgrade. */
  closeWith(code: number): void {
    if (this.readyState === FakeSocket.CLOSED) return;
    this.readyState = FakeSocket.CLOSED;
    const event = { code, reason: '', wasClean: code === 1000 };
    for (const listener of this.closeListeners) listener(event);
    this.onclose?.(event);
  }
}

export const asSocketConstructor = (fake: unknown): SocketConstructor => fake as SocketConstructor;
