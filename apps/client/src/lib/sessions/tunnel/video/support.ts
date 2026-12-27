// Whether this window can show the video of a remote display (DRS-004). A browser can say that it decodes VP8 and
// then give nothing, hold each picture back, or give wrong colours (Firefox, above 576 rows), so two small pictures are
// decoded and looked at.
import { startDecoding, type DecoderConstructor } from './decoding';
import { drawAreas } from './drawing';
import { bytesOf } from './wire';

/** A session waits at most this long for the answer, once for each start of the app. */
export const CHECK_LIMIT_MS = 1500;

/** Key frames of `crates/vp8`: a quarter in each colour of `QUARTERS`, one picture for each of the two kinds of colours. */
const PICTURES: readonly { readonly height: number; readonly frame: string }[] = [
  {
    height: 192,
    frame: '0BUAnQEqQAHAADkVAAccIhYWImYSICgIb53R3QXwD+wH8B/0sp7fAv5B+JOqK8g/En8ZuRiO/RCSoSfmGlfDc4cfuRnos59ZbCwD5+YaXH7j'
      + 'Z25j9yM9FnPvkSXGw3zDS4/cjMAwfuRnos598wu5Ms598iV1dXV1dXV1dXVu9LS0tLS0tLS3nH7kZ4FG0Ks9FnPvmGiEuNhvmGlx+5GYBg/c'
      + 'jPRZz75hdyZZz75hpcfuRTPCiAqy4P7pj0nRoG55/IDn7uPL14vEBVL2kMlsKnh1aOq8lAz+qVei9QFcCUVDyUkJaRRRRRRTr/8LxqDjBJ/s'
      + 'jU91hojLoCVisVisVisiGwP+cafZBgA=',
  },
  {
    height: 640,
    frame: 'kDcAnQEqQAGAAjkVAAccIhYWImYSICgIb57AfAfwH7U/oD+zMp7fMX4D+Eus1cB/CX8VeQF7S5n4K3ojGspM3zFEBRSxxAUUsQBcUscQFFLH'
      + 'EAnwVjiAopY4gKH87PKKWOICiljZuWHeWS30UscPmjqcQFFLHEBRRI35RSxxAUUscKeCscQFFLHEBQ/nZ5RSxxAUUsbNyw7yyW+iljh80dTi'
      + 'AopY4gKKJG/KKWOICiljhTwVjiAopY4gKH87PKKWOICiljZuWHeWS30UscPmjqcQFFLHEBRRI35RSxxAUUscKeCscQFFLHEBQ/nZ5RSxxAUU'
      + 'sbNyw7yyUPUQs29D21ELNvQ9ib21ELNvQ9tRC1jkzswxwXFLHEBRSxxAJ8FY4gKKWOICh/OzyiljiAopY2blh3lkt9FLHD5o6nEBRSxxAUUS'
      + 'N+UUscQFFLHCngrHEBRSxxAUP52eUUscQFFLGzcsO8slvopY4fNHU4gKKWOICiiRvyiljiAopY4U8FY4gKKWOICh/OzyiljiAopY2blh3lkt'
      + '9FLHD5o6nEBRSxxAUUSN+UUscQFFLHCngrHEBRSxxAUP52eUUscQFFLGzcsO8slAAP7wP1q/NAnxofjJnQ3zz98HoX3JzFWk8lmoqml68EH1'
      + 'jA6I8JL14IPrGB1HcX/mMS2brsHqmH5UJLiNCnWPWOBf9vsmyrIEwlSEu9F+VVyoKgug8LjkYHn4Fh7PSa3hmm9RBg22cU9Fnbq/gA==',
  },
];
const WIDTH = 320;
const QUARTERS: readonly (readonly [red: number, green: number, blue: number])[] = [
  [225, 40, 160],
  [40, 220, 60],
  [50, 70, 200],
  [235, 235, 235],
];
/** Video is not exact, and a browser may add noise to what a page reads from a canvas: right colours are up to 8 beside
 * these, and the other kind of colours is 27 beside them. */
const NEAR = 16;

/** Reads one pixel of `picture` as a session draws it; `undefined` where there is no canvas. */
export type ReadPixel = (picture: VideoFrame, x: number, y: number) => readonly number[] | undefined;

const readFromCanvas: ReadPixel = (picture, x, y) => {
  const canvas = document.createElement('canvas');
  canvas.width = WIDTH;
  canvas.height = picture.displayHeight;
  if (!drawAreas(canvas, picture, [{ x, y, width: 1, height: 1 }])) return undefined;
  const shown = canvas.getContext('2d')?.getImageData(x, y, 1, 1);
  return shown === undefined ? undefined : [...shown.data];
};

function hasTheColours(picture: VideoFrame, height: number, read: ReadPixel): boolean {
  return QUARTERS.every((colour, quarter) => {
    const x = WIDTH / 4 + (quarter % 2) * (WIDTH / 2);
    const y = height / 4 + Math.floor(quarter / 2) * (height / 2);
    const shown = read(picture, x, y);
    return shown !== undefined && colour.every((level, part) => Math.abs((shown[part] ?? 0) - level) <= NEAR);
  });
}

/** Whether `Decoder` gives the right pictures, each at once and with no later frame. */
export async function canShowVideo(Decoder: DecoderConstructor, read: ReadPixel = readFromCanvas): Promise<boolean> {
  const right = await Promise.all(PICTURES.map(({ height, frame }) => showsRight(Decoder, height, frame, read)));
  return right.every(Boolean);
}

function showsRight(Decoder: DecoderConstructor, height: number, frame: string, read: ReadPixel): Promise<boolean> {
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
        const right = hasTheColours(picture, height, read);
        picture.close();
        answer(right);
      },
      () => {
        answer(false);
      },
    );
    decoding.decode(bytesOf([frame]), true);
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
