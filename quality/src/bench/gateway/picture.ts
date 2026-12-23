// What a frame draws: the areas of its images and filled rectangles, to check that the whole screen came (pure).
import type { Place, Size } from "./desktop.ts";

/** The size of a PNG or JPEG, from its first bytes. */
export function imageSize(bytes: Buffer): Size {
  if (bytes.readUInt32BE(0) === 0x89504e47) return { width: bytes.readUInt32BE(16), height: bytes.readUInt32BE(20) };
  // Each JPEG segment holds its length; the start of frame (C0 to C2) holds the size.
  for (let at = 2; at + 9 < bytes.length; at += 2 + bytes.readUInt16BE(at + 2)) {
    const marker = bytes[at + 1] ?? 0;
    if (marker >= 0xc0 && marker <= 0xc2) return { width: bytes.readUInt16BE(at + 7), height: bytes.readUInt16BE(at + 5) };
  }
  throw new Error("bench: an image that is neither PNG nor JPEG");
}

export interface DrawnArea extends Place, Size {
  kind: "image" | "rectangle";
}

/** The areas that the images and the filled rectangles of one frame draw. A rectangle of black is the empty screen before the device's first update. */
export function areasOf(frame: string[][]): DrawnArea[] {
  return frame.flatMap(([opcode, ...args], at): DrawnArea[] => {
    if (opcode === "img") return [{ kind: "image", x: Number(args[4]), y: Number(args[5]), ...imageSize(Buffer.from(frame[at + 1]?.[2] ?? "", "base64")) }];
    if (opcode !== "rect" || frame[at + 1]?.slice(3, 6).join() === "0,0,0") return [];
    return [{ kind: "rectangle", x: Number(args[1]), y: Number(args[2]), width: Number(args[3]), height: Number(args[4]) }];
  });
}

export const drawsAt = (frame: string[][], { x, y }: Place): boolean =>
  areasOf(frame).some((area) => x >= area.x && x < area.x + area.width && y >= area.y && y < area.y + area.height);

/** The size of the picture that the gateway sends: its last `size` for the screen. */
export function pictureSize(frames: string[][][]): Size {
  const size = frames.flat().findLast(([opcode, layer]) => opcode === "size" && layer === "0");
  if (size === undefined) throw new Error("bench: the gateway sent no size");
  return { width: Number(size[2]), height: Number(size[3]) };
}

export interface Drawn {
  images: number;
  rectangles: number;
  /** The part of the screen that these frames drew, from 0 to 1, counted on every eighth pixel. */
  covered: number;
}

/** What `frames` draw together on a screen of `size`. */
export function drawn(frames: string[][][], size: Size): Drawn {
  const [columns, rows] = [Math.ceil(size.width / 8), Math.ceil(size.height / 8)];
  const seen = new Uint8Array(columns * rows);
  const areas = frames.flatMap(areasOf);
  for (const { x, y, width, height } of areas) {
    for (let row = Math.ceil(y / 8); row < Math.min(rows, (y + height) / 8); row++) {
      for (let column = Math.ceil(x / 8); column < Math.min(columns, (x + width) / 8); column++) seen[row * columns + column] = 1;
    }
  }
  const images = areas.filter(({ kind }) => kind === "image").length;
  return { images, rectangles: areas.length - images, covered: seen.reduce((total, one) => total + one, 0) / seen.length };
}
