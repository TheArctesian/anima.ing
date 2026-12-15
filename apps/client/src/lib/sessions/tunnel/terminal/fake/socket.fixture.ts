// The hub's side of one terminal WebSocket (K4 §8): pass `FAKE_TERMINAL_SOCKET` as `WebSocket`. No vitest import here.
import { FakeSocket, asSocketConstructor } from '../../../fake/socket.fixture';

export type SentFrame = string | Uint8Array;

export class FakeTerminalSocket extends FakeSocket<SentFrame, string | ArrayBuffer> {
  static made: FakeTerminalSocket[] = [];

  /** The binary frames the client sent, joined into one byte string. */
  typed(): number[] {
    return this.frames.filter((frame): frame is Uint8Array => typeof frame !== 'string').flatMap((bytes) => [...bytes]);
  }

  output(bytes: Uint8Array | string): void {
    const data = typeof bytes === 'string' ? new TextEncoder().encode(bytes) : bytes;
    // Built here, not sliced from `data`: the encoder may belong to another realm than the `ArrayBuffer` the link tests.
    const buffer = new ArrayBuffer(data.byteLength);
    new Uint8Array(buffer).set(data);
    this.onmessage?.({ data: buffer });
  }

  control(message: unknown): void {
    this.onmessage?.({ data: typeof message === 'string' ? message : JSON.stringify(message) });
  }

  end(reason: string): void {
    this.control({ type: 'end', reason });
  }
}

export const FAKE_TERMINAL_SOCKET = asSocketConstructor(FakeTerminalSocket);
