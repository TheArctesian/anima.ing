// The hub's side of one session WebSocket under the real Guacamole client (K4 §4, §5): pass `FAKE_TUNNEL_SOCKET` as `WebSocket`. No vitest import here.
import { FakeSocket, asSocketConstructor } from '../../fake/socket.fixture';

/** How many Unicode code points `text` holds: the unit of every Guacamole element length (guacd, the hub). */
export function codePoints(text: string): number {
  return [...text].length;
}

/** `<len>.<opcode>,<len>.<arg>,…;` with lengths in code points (K4 §4): a character outside the BMP counts once. */
export function encodeInstruction(opcode: string, ...args: readonly (string | number)[]): string {
  return `${[opcode, ...args].map((element) => `${String(codePoints(String(element)))}.${String(element)}`).join(',')};`;
}

/** Split one message into instructions, reading each element's length in code points; throws on a malformed one. */
export function decodeInstructions(message: string): string[][] {
  const points = [...message];
  const instructions: string[][] = [];
  let elements: string[] = [];
  let at = 0;
  while (at < points.length) {
    const dot = points.indexOf('.', at);
    const length = Number(points.slice(at, dot).join(''));
    if (dot <= at || !Number.isInteger(length) || length < 0) throw new Error(`malformed instruction at ${String(at)}`);
    const end = dot + 1 + length;
    elements.push(points.slice(dot + 1, end).join(''));
    const terminator = points[end];
    if (terminator === ';') {
      instructions.push(elements);
      elements = [];
    } else if (terminator !== ',') throw new Error(`malformed instruction at ${String(end)}`);
    at = end + 1;
  }
  return instructions;
}

function base64(text: string): string {
  return btoa(String.fromCharCode(...new TextEncoder().encode(text)));
}

export class FakeTunnelSocket extends FakeSocket {
  static made: FakeTunnelSocket[] = [];

  /** The text frames the client sent. */
  get sent(): string[] {
    return this.frames;
  }

  /** The client's instructions, decoded, without its internal pings. */
  sentInstructions(): string[][] {
    return this.sent.flatMap(decodeInstructions).filter(([opcode]) => opcode !== '');
  }

  /** The upgrade succeeds and the hub sends its internal `0.,36.<uuid>;` instruction, which opens the tunnel. */
  override open(uuid = '00000000-0000-4000-8000-000000000000'): void {
    super.open();
    this.receive(encodeInstruction('', uuid));
  }

  /** The hub relays one message (one or more complete instructions). */
  receive(message: string): void {
    this.onmessage?.({ data: message });
  }

  instruction(opcode: string, ...args: readonly (string | number)[]): void {
    this.receive(encodeInstruction(opcode, ...args));
  }

  /** The gateway's first frame: the client turns CONNECTED. */
  sync(timestamp = 0): void {
    this.instruction('sync', timestamp);
  }

  /** The gateway sends `text` as clipboard stream `stream` (`clipboard`, one `blob`, `end`). */
  clipboard(text: string, stream = 0): void {
    this.instruction('clipboard', stream, 'text/plain');
    this.instruction('blob', stream, base64(text));
    this.instruction('end', stream);
  }

  /** The hub relays a gateway `error` with its fixed text (R-035). */
  gatewayError(status: number): void {
    this.instruction('error', 'Aborted. See logs.', status);
  }

  disconnect(): void {
    this.instruction('disconnect');
  }
}

export const FAKE_TUNNEL_SOCKET = asSocketConstructor(FakeTunnelSocket);
