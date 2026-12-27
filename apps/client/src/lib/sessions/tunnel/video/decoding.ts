// One stream of VP8 of a remote display (K4 Section 4, DRS-004), decoded by the browser's own WebCodecs.

const CODEC = 'vp8';

/** VP8 cannot say which colours it has. The gateway codes a picture of more rows in BT.709, any other in BT.601. */
const MOST_ROWS_OF_BT_601 = 576;

/** The rows of the picture of a key frame, from its header (RFC 6386 Section 9.1). */
const rowsOf = (key: Uint8Array): number => (((key[9] ?? 0) << 8) | (key[8] ?? 0)) & 0x3fff;

const coloursOf = (rows: number): VideoColorSpaceInit => ({
  primaries: 'bt709',
  transfer: 'iec61966-2-1',
  matrix: rows > MOST_ROWS_OF_BT_601 ? 'bt709' : 'smpte170m',
  fullRange: false,
});

export type DecoderConstructor = typeof VideoDecoder;

export interface Decoding {
  /** One frame, the first of which is a key frame; its picture comes to `onpicture`, in the order of the frames. */
  decode(frame: Uint8Array<ArrayBuffer>, key: boolean): void;
  /** Gives the pictures of the frames that it has, then ends. */
  finish(): void;
  /** Ends at once: no picture comes after it. */
  close(): void;
}

/** `onpicture` must close each picture that it gets. Nothing comes after `onfail`. Neither runs inside a call. */
export function startDecoding(Decoder: DecoderConstructor, onpicture: (picture: VideoFrame) => void, onfail: () => void): Decoding {
  let ended = false;
  const close = () => {
    if (ended) return;
    ended = true;
    if (decoder.state !== 'closed') decoder.close();
  };
  const fail = () => {
    if (ended) return;
    close();
    queueMicrotask(onfail);
  };
  const decoder = new Decoder({
    output: (picture) => {
      if (ended) picture.close();
      else onpicture(picture);
    },
    error: fail,
  });
  let frames = 0;
  const attempt = (step: () => void) => {
    try {
      if (!ended) step();
    } catch {
      // WebCodecs throws on a configuration or a frame that it does not take; the caller goes back to pictures.
      fail();
    }
  };
  return {
    decode: (data, key) => {
      attempt(() => {
        if (key) decoder.configure({ codec: CODEC, optimizeForLatency: true, colorSpace: coloursOf(rowsOf(data)) });
        decoder.decode(new EncodedVideoChunk({ type: key ? 'key' : 'delta', timestamp: frames, data }));
        frames += 1;
      });
    },
    finish: () => {
      attempt(() => {
        decoder.flush().then(close, fail);
      });
    },
    close,
  };
}
