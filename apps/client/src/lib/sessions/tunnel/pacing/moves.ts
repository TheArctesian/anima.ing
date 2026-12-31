/** The tunnel under the pace: its own send, and the bytes that its socket still holds to send. */
export interface PacedLine {
  send(elements: readonly unknown[]): void;
  buffered(): number;
}

export interface PaceTimer {
  set(callback: () => void, ms: number): unknown;
  clear(handle: unknown): void;
}

/** While a move waits, the socket is read this often: a WebSocket has no event for an empty send queue. */
export const DRAIN_CHECK_MS = 8;

export interface MovePace {
  /** One instruction of the client, in the order the client gave it. */
  send(elements: readonly unknown[]): void;
  /** The tunnel went: a move that waits is dropped, so no input from before a drop is sent again (RA-060). */
  stop(): void;
}

/** The button mask of a `mouse` instruction, `mouse x y mask` (K4 §4). */
function maskOf(elements: readonly unknown[]): string {
  return String(elements[3]);
}

/**
 * The pace of the mouse on a tunnel (TRL-007). A move is a `mouse` instruction with the same buttons as the one
 * before it; it goes only while the socket holds no bytes, else only the newest position waits and goes when the
 * socket is empty. A change of a button or of the wheel, and each key, go at once, in order, after the position
 * that waits. Every other instruction goes at once.
 */
export function paceMoves(line: PacedLine, timer: PaceTimer): MovePace {
  let held: readonly unknown[] | undefined;
  let lastMask = '0';
  let check: unknown;
  let stopped = false;

  const clearCheck = () => {
    if (check !== undefined) timer.clear(check);
    check = undefined;
  };
  const flush = () => {
    clearCheck();
    const move = held;
    held = undefined;
    if (move !== undefined) line.send(move);
  };
  const drain = () => {
    check = undefined;
    if (held === undefined || stopped) return;
    if (line.buffered() === 0) flush();
    else check = timer.set(drain, DRAIN_CHECK_MS);
  };

  return {
    send(elements) {
      if (stopped) return;
      const opcode = elements[0];
      if (opcode === 'mouse') {
        const mask = maskOf(elements);
        const moved = mask === lastMask;
        lastMask = mask;
        if (moved) {
          held = elements;
          if (check === undefined) drain();
          return;
        }
      }
      if (opcode === 'mouse' || opcode === 'key') flush();
      line.send(elements);
    },
    stop() {
      stopped = true;
      held = undefined;
      clearCheck();
    },
  };
}
