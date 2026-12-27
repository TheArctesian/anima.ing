// A decoder that a test answers: jsdom has no WebCodecs.
import type { DecoderConstructor } from '../video/decoding';

/** A picture that only knows its name and whether it was closed. */
export interface FakePicture {
  readonly name: string;
  closed: boolean;
}

export class FakeDecoder {
  static made: FakeDecoder[] = [];
  state: CodecState = 'unconfigured';
  /** The frames that came, as `key` or `delta` and their bytes. */
  readonly frames: [type: string, bytes: number[]][] = [];
  config: VideoDecoderConfig | undefined;
  readonly #init: VideoDecoderInit;
  #flushed: (() => void) | undefined;

  constructor(init: VideoDecoderInit) {
    this.#init = init;
    FakeDecoder.made.push(this);
  }

  static latest(): FakeDecoder {
    const latest = FakeDecoder.made.at(-1);
    if (latest === undefined) throw new Error('no decoder was made');
    return latest;
  }

  configure(config: VideoDecoderConfig): void {
    this.config = config;
    this.state = 'configured';
  }

  decode(chunk: EncodedVideoChunk): void {
    if (this.state !== 'configured') throw new DOMException('closed', 'InvalidStateError');
    this.frames.push([chunk.type, [...(chunk as unknown as FakeChunk).bytes]]);
  }

  flush(): Promise<void> {
    return new Promise((resolve) => {
      this.#flushed = resolve;
    });
  }

  close(): void {
    this.state = 'closed';
  }

  gives(name: string): FakePicture {
    const picture = { name, closed: false, close: () => (picture.closed = true) };
    this.#init.output(picture as unknown as VideoFrame);
    return picture;
  }

  fails(): void {
    this.state = 'closed';
    this.#init.error(new DOMException('no', 'EncodingError'));
  }

  /** All that was asked of it is decoded. */
  flushes(): void {
    this.#flushed?.();
  }
}

export const FAKE_DECODER = FakeDecoder as unknown as DecoderConstructor;

export class FakeChunk {
  readonly type: EncodedVideoChunkType;
  readonly bytes: Uint8Array;
  constructor(init: EncodedVideoChunkInit) {
    this.type = init.type;
    this.bytes = init.data as Uint8Array;
  }
}
