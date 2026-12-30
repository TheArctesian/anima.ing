// Whether this window can show the video of a remote display (DRS-004). A browser can say that it decodes H.264 and
// then give nothing (a Linux computer without the plugins of GStreamer), hold each picture back, or give wrong colours,
// so one small picture is decoded and looked at.
import { startDecoding, type DecoderConstructor } from './decoding';
import { drawAreas } from './drawing';
import { bytesOf } from './wire';

/** A session waits at most this long for the answer, once for each start of the app. */
export const CHECK_LIMIT_MS = 1500;

/** One key frame of `crates/session-video`: 320 by 192 pixels, a quarter in each colour of `QUARTERS`. */
const PICTURE =
  'AAAAAWdCwA2MaBQZJqAhoCDwiEagAAAAAWjOPIAAAAABZbgABBOIxQABA/jgAMcAAQJJOTk5OTk5OTk4jFAAEDiOAAxwABBVk5OTk5OTk5OTrr'
  + 'rrrrrrrrp66666666666666666666euuuuuuuuuuuuuuuuuuunrrrrrrrrrrrrrrrrrrrp66666666666666666666euuuuuuuuubUcAAQKI4A'
  + 'AgZ2tra2tra2traxRIoAAhMQwNFhgI4ZTTTTEvEvEvPe1tbW1tbW1tbWuuuuuuuuuuZ/HzLalpaWlpaWlpa6666666666enrrrrrrrrrrrrrrr'
  + 'rrrp6euuuuuuuuuuuuuuuuuunp6666666666666666666enrrrrrrrrw==';
const WIDTH = 320;
const HEIGHT = 192;
const QUARTERS: readonly (readonly [red: number, green: number, blue: number])[] = [
  [200, 40, 40],
  [40, 160, 60],
  [50, 70, 200],
  [235, 235, 235],
];
/** Video is not exact, and a browser may add noise to what a page reads from a canvas. */
const NEAR = 24;

/** Reads one pixel of `picture` as a session draws it; `undefined` where there is no canvas. */
export type ReadPixel = (picture: VideoFrame, x: number, y: number) => readonly number[] | undefined;

const readFromCanvas: ReadPixel = (picture, x, y) => {
  const canvas = document.createElement('canvas');
  canvas.width = WIDTH;
  canvas.height = HEIGHT;
  if (!drawAreas(canvas, picture, [{ x, y, width: 1, height: 1 }])) return undefined;
  const shown = canvas.getContext('2d')?.getImageData(x, y, 1, 1);
  return shown === undefined ? undefined : [...shown.data];
};

function hasTheColours(picture: VideoFrame, read: ReadPixel): boolean {
  return QUARTERS.every((colour, quarter) => {
    const x = WIDTH / 4 + (quarter % 2) * (WIDTH / 2);
    const y = HEIGHT / 4 + Math.floor(quarter / 2) * (HEIGHT / 2);
    const shown = read(picture, x, y);
    return shown !== undefined && colour.every((level, part) => Math.abs((shown[part] ?? 0) - level) <= NEAR);
  });
}

/** Whether `Decoder` gives the right picture, at once and with no later unit. */
export function canShowVideo(Decoder: DecoderConstructor, read: ReadPixel = readFromCanvas): Promise<boolean> {
  return new Promise((resolve) => {
    const answer = (works: boolean) => {
      clearTimeout(limit);
      decoding.close();
      resolve(works);
    };
    const limit = setTimeout(() => {
      answer(false);
    }, CHECK_LIMIT_MS);
    const decoding = startDecoding(
      Decoder,
      (picture) => {
        const right = hasTheColours(picture, read);
        picture.close();
        answer(right);
      },
      () => {
        answer(false);
      },
    );
    decoding.decode(bytesOf([PICTURE]), true);
  });
}

let checked: Promise<DecoderConstructor | undefined> | undefined;

/** The decoder of this window, or `undefined` when it cannot show the video; the check runs once. */
export function videoDecoder(): Promise<DecoderConstructor | undefined> {
  checked ??= (async () => {
    // WebCodecs is there only in a secure context: the app, or a hub with https.
    const Decoder = (globalThis as { VideoDecoder?: DecoderConstructor }).VideoDecoder;
    return Decoder !== undefined && (await canShowVideo(Decoder)) ? Decoder : undefined;
  })();
  return checked;
}
