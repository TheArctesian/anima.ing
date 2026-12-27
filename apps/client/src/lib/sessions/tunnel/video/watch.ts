// Takes the video of Anima's gateway out of the instructions of one Guacamole tunnel (K4 Section 4, DRS-004).
import type Guacamole from '../vendor/guacamole.js';
import { startDecoding, type DecoderConstructor, type Decoding } from './decoding';
import { drawInOrder } from './order';
import { areasOf, bytesOf, isVideoStart } from './wire';

/** The end of the session does not wait for a picture. */
const ENDS = new Set(['error', 'disconnect']);

/** The stream of the last `video` instruction, with the blobs of the frame that is coming. */
interface Stream {
  readonly index: string;
  readonly decoding: Decoding;
  blobs: string[];
}

export interface VideoWatch {
  /** Safe to call more than once. */
  stop(): void;
}

/** Call it before the tunnel connects, and only when the client asks for video. */
export function watchVideo(tunnel: Guacamole.Tunnel, display: Guacamole.Display, Decoder: DecoderConstructor): VideoWatch {
  const instruction = tunnel.oninstruction;
  const pass = (opcode: string, args: string[]) => instruction?.(opcode, args);
  let stream: Stream | undefined;
  let ended = false;
  const end = () => {
    ended = true;
    stream?.decoding.close();
    stream = undefined;
  };
  /** The gateway sends the whole screen again, as pictures, when it hears this. */
  const fail = () => {
    if (ended) return;
    end();
    tunnel.sendMessage('video', 'off');
    order.giveUp();
  };
  const order = drawInOrder(display, pass, fail);

  const start = (args: readonly string[]) => {
    const [index] = args;
    if (index === undefined || !isVideoStart(args)) {
      fail();
      return;
    }
    // The last pictures of the stream before may still come; they belong to the oldest frames.
    stream?.decoding.finish();
    stream = { index, blobs: [], decoding: startDecoding(Decoder, order.picture, fail) };
  };
  const frame = (args: readonly string[]) => {
    const areas = areasOf(args);
    if (stream === undefined || areas === undefined) {
      fail();
      return;
    }
    order.frame(areas);
    stream.decoding.decode(bytesOf(stream.blobs), args[0] === '1');
    stream.blobs = [];
  };

  tunnel.oninstruction = (opcode, args) => {
    if (opcode === 'video' || opcode === 'areas') {
      // After `video,off` the gateway's last frames may still come.
      if (!ended) (opcode === 'video' ? start : frame)(args);
    } else if (opcode === 'blob' && stream !== undefined && args[0] === stream.index) {
      stream.blobs.push(args[1] ?? '');
    } else if (ENDS.has(opcode)) {
      pass(opcode, args);
    } else {
      order.instruction(opcode, args);
    }
  };

  return {
    stop: () => {
      end();
      order.clear();
    },
  };
}
