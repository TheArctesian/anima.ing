// The hub's side of one files WebSocket (K4 §9), driven by hand.
import { FakeSocket, asSocketConstructor } from '../../../fake/socket.fixture';

export type SentFrame = string | ArrayBuffer;

export class FakeFilesSocket extends FakeSocket<SentFrame, unknown> {
  static made: FakeFilesSocket[] = [];

  types(): unknown[] {
    return this.messages().map((message) => message.type);
  }

  binarySizes(): number[] {
    return this.frames.filter((frame): frame is ArrayBuffer => typeof frame !== 'string').map((frame) => frame.byteLength);
  }

  text(message: unknown): void {
    this.onmessage?.({ data: typeof message === 'string' ? message : JSON.stringify(message) });
  }

  bytes(length: number, fill = 7): void {
    // Built here, not taken from a typed array of another realm: the link tests `instanceof ArrayBuffer`.
    const buffer = new ArrayBuffer(length);
    new Uint8Array(buffer).fill(fill);
    this.onmessage?.({ data: buffer });
  }
}

export const FAKE_FILES_SOCKET = asSocketConstructor(FakeFilesSocket);
