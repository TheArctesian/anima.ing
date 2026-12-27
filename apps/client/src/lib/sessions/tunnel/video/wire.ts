// The instructions of the video from Anima's gateway (K4 Section 4). Pure.

export interface Area {
  readonly x: number;
  readonly y: number;
  readonly width: number;
  readonly height: number;
}

/** What the client asks for in the connect data of the tunnel (K4 Section 2). */
export const ASKED_VIDEO = 'video=h264';

const MIMETYPE = 'video/h264';
const SCREEN_LAYER = '0';

/** `video,<stream>,<layer>,<mimetype>`: the only kind that the client asks for, on the remote screen. */
export function isVideoStart([, layer, mimetype]: readonly string[]): boolean {
  return layer === SCREEN_LAYER && mimetype === MIMETYPE;
}

/** `areas,<key>,<x>,<y>,<width>,<height>,…`; `undefined` when it is not of that form. */
export function areasOf([key, ...numbers]: readonly string[]): Area[] | undefined {
  if ((key !== '0' && key !== '1') || numbers.length % 4 !== 0) return undefined;
  if (numbers.some((number) => !/^\d{1,5}$/.test(number))) return undefined;
  const areas: Area[] = [];
  for (let at = 0; at < numbers.length; at += 4) {
    const [x = 0, y = 0, width = 0, height = 0] = numbers.slice(at, at + 4).map(Number);
    areas.push({ x, y, width, height });
  }
  return areas;
}

/** The bytes of one access unit from its base64 blobs, each of which is a whole number of bytes. */
export function bytesOf(blobs: readonly string[]): Uint8Array<ArrayBuffer> {
  const text = blobs.map((blob) => atob(blob)).join('');
  const bytes = new Uint8Array(text.length);
  for (let at = 0; at < text.length; at += 1) bytes[at] = text.charCodeAt(at);
  return bytes;
}
