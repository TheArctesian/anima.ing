// The Guacamole instructions between the hub and the gateway: `length.text` elements, a comma between them, a semicolon at the end (pure).

const COMMA = 0x2c;
const DOT = 0x2e;
const SEMICOLON = 0x3b;

export function encoded(opcode: string, ...args: (string | number)[]): string {
  return `${[opcode, ...args].map((element) => `${[...String(element)].length}.${element}`).join(",")};`;
}

/** Cuts a stream of bytes into instructions. The gateway sends ASCII only, so a length in characters is one in bytes. */
export class InstructionReader {
  private unread: Buffer = Buffer.alloc(0);

  /** Each whole instruction so far: the opcode, then its arguments. */
  feed(bytes: Buffer): string[][] {
    this.unread = this.unread.length === 0 ? bytes : Buffer.concat([this.unread, bytes]);
    const whole: string[][] = [];
    let from = 0;
    for (;;) {
      const next = instructionAt(this.unread, from);
      if (next === null) break;
      whole.push(next.elements);
      from = next.end;
    }
    this.unread = this.unread.subarray(from);
    return whole;
  }
}

function instructionAt(bytes: Buffer, from: number): { elements: string[]; end: number } | null {
  const elements: string[] = [];
  let at = from;
  for (;;) {
    const dot = bytes.indexOf(DOT, at);
    if (dot === -1) return null;
    const end = dot + 1 + Number(bytes.toString("latin1", at, dot));
    if (Number.isNaN(end)) throw new Error("bench: the gateway sent a length that is not a number");
    if (end >= bytes.length) return null;
    elements.push(bytes.toString("latin1", dot + 1, end));
    if (bytes[end] === SEMICOLON) return { elements, end: end + 1 };
    if (bytes[end] !== COMMA) throw new Error("bench: the gateway sent an element with no end");
    at = end + 1;
  }
}
