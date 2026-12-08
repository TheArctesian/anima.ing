import { terminalSize, TERMINAL_WRITE_LIMIT, type DefaultTerminalRequest, type TerminalReply, type TerminalSize } from '$lib/agent-threads/workspace/terminal';
import type { TerminalScreen } from '$lib/sessions/screen/screen';
import type { TerminalReply as TerminalCallReply } from './calls';

type Phase = 'closed' | 'opening' | 'ready' | 'closing' | 'ended' | 'failed';
const POLL_MS = 180;
const READ_RETRY_MS = [250, 500, 1_000, 2_000] as const;
const MAX_INPUT = TERMINAL_WRITE_LIMIT * 8;
const BAD_REPLY = 'The local terminal sent an invalid reply.';
const OUTPUT_SKIPPED = 'Some terminal output was skipped.';

function sameSize(a: TerminalSize, b: TerminalSize | null): boolean {
  return b !== null && a.rows === b.rows && a.cols === b.cols;
}

/** One drawer attachment. Only Close terminal ends the PTY; leaving the drawer detaches this screen. */
export class LocalTerminalConnection {
  phase = $state<Phase>('closed');
  screen = $state.raw<TerminalScreen | null>(null);
  problem = $state<string | null>(null);
  notice = $state<string | null>(null);
  mayClose = $state(false);

  #detached = false;
  #generation = 0;
  #timer: ReturnType<typeof setTimeout> | undefined;
  #after = 0;
  #keys: number[] = [];
  #writing: number | null = null;
  #resizing: number | null = null;
  #sizeWanted: TerminalSize | null = null;
  #sizeSent: TerminalSize | null = null;

  constructor(
    private readonly thread: string,
    private readonly call: (request: DefaultTerminalRequest) => Promise<TerminalCallReply>,
  ) {}

  get canOpen(): boolean {
    return this.phase === 'closed' || this.phase === 'ended' || this.phase === 'failed';
  }

  async open(openScreen: () => Promise<TerminalScreen>): Promise<void> {
    if (this.#detached || !this.canOpen) return;
    this.phase = 'opening';
    this.problem = null;
    this.notice = null;
    this.screen?.dispose();
    this.screen = null;
    this.#after = 0;
    const screen = await openScreen().catch(() => null);
    if (this.#detached) {
      screen?.dispose();
      return;
    }
    if (screen === null) {
      this.#failed('The terminal display could not open.');
      return;
    }
    this.screen = screen;
    const size = terminalSize(screen.size());
    const reply = await this.call({ kind: 'open', thread: this.thread, ...size });
    if (this.#detached || !this.#readyReply(reply)) return;
    this.#sizeSent = size;
    this.phase = 'ready';
    this.mayClose = true;
    screen.fit();
    screen.focus();
    void this.#read(this.#generation);
  }

  async close(): Promise<void> {
    if (!this.mayClose || this.#detached || this.phase === 'opening' || this.phase === 'closing') return;
    this.#stop();
    this.phase = 'closing';
    const reply = await this.call({ kind: 'close', thread: this.thread });
    if (this.#detached || !this.#readyReply(reply)) return;
    this.phase = 'ended';
    this.mayClose = false;
  }

  detach(): void {
    this.#detached = true;
    this.#stop();
    this.screen?.dispose();
    this.screen = null;
  }

  input(bytes: Uint8Array): void {
    const generation = this.#generation;
    if (!this.#running(generation) || bytes.length === 0) return;
    if (bytes.length + this.#keys.length > MAX_INPUT) {
      this.notice = 'The terminal is busy. This input was not sent.';
      return;
    }
    this.#keys.push(...bytes);
    if (this.#writing !== generation) void this.#send(generation);
  }

  resize(size: TerminalSize): void {
    const generation = this.#generation;
    if (!this.#running(generation)) return;
    this.#sizeWanted = terminalSize(size);
    if (this.#resizing !== generation) void this.#fit(generation);
  }

  overflow(): void {
    this.notice = OUTPUT_SKIPPED;
  }

  #stop(): void {
    this.#generation += 1;
    clearTimeout(this.#timer);
    this.#keys = [];
    this.#sizeWanted = null;
  }

  #running(generation: number): boolean {
    return !this.#detached && this.phase === 'ready' && this.#generation === generation;
  }

  #failed(words: string): void {
    this.#stop();
    this.phase = 'failed';
    this.problem = words;
  }

  #readyReply(reply: TerminalReply): boolean {
    if (reply.kind === 'ready') return true;
    this.#failed(reply.kind === 'refused' ? reply.words : BAD_REPLY);
    return false;
  }

  async #read(generation: number, retry = 0): Promise<void> {
    if (!this.#running(generation)) return;
    const after = this.#after;
    const reply = await this.call({ kind: 'read', thread: this.thread, after });
    if (!this.#running(generation)) return;
    if (reply.kind !== 'chunk') {
      this.#interruptedRead(reply, generation, retry);
      return;
    }
    const first = reply.next - reply.bytes.length;
    if (first < after || (!reply.skipped && first !== after) || (reply.skipped && first === after)) {
      this.#failed(BAD_REPLY);
      return;
    }
    if (reply.skipped) {
      this.screen?.reset();
      this.overflow();
    }
    if (reply.bytes.length > 0) this.screen?.write(reply.bytes);
    this.#after = reply.next;
    if (reply.ended) {
      this.#stop();
      this.phase = 'ended';
      this.mayClose = false;
    } else this.#timer = setTimeout(() => void this.#read(generation), POLL_MS);
  }

  #interruptedRead(reply: TerminalCallReply, generation: number, retry: number): void {
    const delay = READ_RETRY_MS[retry];
    if (delay !== undefined && reply.retryRead === true) {
      this.#timer = setTimeout(() => void this.#read(generation, retry + 1), delay);
      return;
    }
    this.#failed(reply.kind === 'refused' ? reply.words : BAD_REPLY);
  }

  async #send(generation: number): Promise<void> {
    this.#writing = generation;
    while (this.#running(generation) && this.#keys.length > 0) {
      const bytes = this.#keys.splice(0, TERMINAL_WRITE_LIMIT);
      const reply = await this.call({ kind: 'write', thread: this.thread, bytes });
      if (!this.#running(generation) || !this.#readyReply(reply)) break;
    }
    if (this.#writing === generation) this.#writing = null;
  }

  async #fit(generation: number): Promise<void> {
    this.#resizing = generation;
    while (this.#running(generation) && this.#sizeWanted !== null) {
      const size = this.#sizeWanted;
      this.#sizeWanted = null;
      if (sameSize(size, this.#sizeSent)) continue;
      const reply = await this.call({ kind: 'resize', thread: this.thread, ...size });
      if (!this.#running(generation) || !this.#readyReply(reply)) break;
      this.#sizeSent = size;
    }
    if (this.#resizing === generation) this.#resizing = null;
  }
}
