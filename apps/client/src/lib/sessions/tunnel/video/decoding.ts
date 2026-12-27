// One stream of H.264 of a remote display (K4 Section 4, DRS-004), decoded by the browser's own WebCodecs.

/** Baseline, which has no picture that waits for a later one, up to 3840 by 2160 at 30 each second (level 5.1). */
const CODEC = 'avc1.42E033';

export type DecoderConstructor = typeof VideoDecoder;

export interface Decoding {
  /** One access unit in the Annex B form; its picture comes to `onpicture`, in the order of the units. */
  decode(unit: Uint8Array<ArrayBuffer>, key: boolean): void;
  /** Gives the pictures of the units that it has, then ends. */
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
  let units = 0;
  const attempt = (step: () => void) => {
    try {
      if (!ended) step();
    } catch {
      // WebCodecs throws on a configuration or a unit that it does not take; the caller goes back to pictures.
      fail();
    }
  };
  attempt(() => {
    decoder.configure({ codec: CODEC, optimizeForLatency: true });
  });
  return {
    decode: (data, key) => {
      attempt(() => {
        decoder.decode(new EncodedVideoChunk({ type: key ? 'key' : 'delta', timestamp: units, data }));
        units += 1;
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
