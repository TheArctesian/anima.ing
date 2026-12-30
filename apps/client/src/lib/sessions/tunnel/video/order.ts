// Keeps the order of what the gateway sends while a frame of video decodes. The library knows no video, and a frame
// takes some milliseconds to decode, so what comes after a frame waits for its picture: the display then changes in
// the order of the gateway, and each `sync` answers what is really drawn (DRS-005).
import type Guacamole from '../vendor/guacamole.js';
import { drawAreas } from './drawing';
import type { Area } from './wire';

/** A decoder that gives no picture for this long is broken: 3 to 12 ms is usual. */
export const PICTURE_LIMIT_MS = 3000;

interface Frame {
  readonly areas: readonly Area[];
  picture: VideoFrame | undefined;
}

type Held = { readonly instruction: readonly [opcode: string, args: string[]] } | { readonly frame: Frame };

function draw(display: Guacamole.Display, { areas, picture }: Frame): void {
  display.flush(() => {
    if (picture === undefined) return;
    drawAreas(display.getDefaultLayer().getCanvas(), picture, areas);
    picture.close();
  });
}

export interface DrawingOrder {
  /** Passes the instruction on, after each frame that came before it. */
  instruction(opcode: string, args: string[]): void;
  /** A frame, whose picture comes later: it changes only `areas` of the display. */
  frame(areas: readonly Area[]): void;
  /** The picture of the oldest frame that has none; it closes the picture. */
  picture(picture: VideoFrame): void;
  /** No picture comes any more: the frames without one are not drawn. */
  giveUp(): void;
  /** Nothing that waits is drawn or passed on. */
  clear(): void;
}

/** `onlate` runs when a picture takes too long. */
export function drawInOrder(display: Guacamole.Display, pass: (opcode: string, args: string[]) => void, onlate: () => void): DrawingOrder {
  let held: Held[] = [];
  let limit: ReturnType<typeof setTimeout> | undefined;

  const release = () => {
    clearTimeout(limit);
    limit = undefined;
    for (let next = held[0]; next !== undefined; next = held[0]) {
      if ('frame' in next && next.frame.picture === undefined) {
        limit = setTimeout(onlate, PICTURE_LIMIT_MS);
        return;
      }
      held.shift();
      if ('frame' in next) draw(display, next.frame);
      else pass(...next.instruction);
    }
  };

  return {
    instruction: (opcode, args) => {
      if (held.length === 0) pass(opcode, args);
      else held.push({ instruction: [opcode, args] });
    },
    frame: (areas) => {
      held.push({ frame: { areas, picture: undefined } });
      limit ??= setTimeout(onlate, PICTURE_LIMIT_MS);
    },
    picture: (picture) => {
      const next = held.find((one) => 'frame' in one && one.frame.picture === undefined);
      if (next === undefined || !('frame' in next)) {
        picture.close();
        return;
      }
      next.frame.picture = picture;
      release();
    },
    giveUp: () => {
      held = held.filter((one) => !('frame' in one) || one.frame.picture !== undefined);
      release();
    },
    clear: () => {
      clearTimeout(limit);
      for (const one of held) if ('frame' in one) one.frame.picture?.close();
      held = [];
    },
  };
}
