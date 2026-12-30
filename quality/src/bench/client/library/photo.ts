// Photos of 12 megapixels for the scanners of the page, drawn by the browser of the metric: a barcode or a QR code on a noisy cover, a little turned.
import type { Browser } from "../engine.ts";

const WIDTH = 4032;
const HEIGHT = 3024;
const LEFT = ["0001101", "0011001", "0010011", "0111101", "0100011", "0110001", "0101111", "0111011", "0110111", "0001011"];
/** Which digits of the left half have the other set of bars: they hold the first digit of the code. */
const PARITY = ["000000", "001011", "001101", "001110", "010011", "011001", "011100", "010101", "010110", "011010"];

const inverse = (bars: string): string => [...bars].map((bar) => (bar === "1" ? "0" : "1")).join("");
const mirrored = (bars: string): string => [...bars].reverse().join("");

/** The 95 modules of an EAN-13 code, `1` for a dark one (pure). */
export function barsOf(code: string): string {
  const digits = [...code].map(Number);
  const barsAt = (at: number): string => LEFT[digits[at] ?? 0] ?? "";
  const left = Array.from({ length: 6 }, (_, at) => (PARITY[digits[0] ?? 0]?.[at] === "1" ? mirrored(inverse(barsAt(at + 1))) : barsAt(at + 1)));
  const right = Array.from({ length: 6 }, (_, at) => inverse(barsAt(at + 7)));
  return `101${left.join("")}01010${right.join("")}101`;
}

/** The dark modules by row, and the size of the code in the photo. */
export interface Code {
  modules: readonly (readonly boolean[])[];
  width: number;
  height: number;
}

export const barcodeOf = (isbn: string): Code => ({ modules: [[...barsOf(isbn)].map((bar) => bar === "1")], width: 1520, height: 620 });

const drawing = ({ modules, width, height }: Code): string => `(() => {
  const canvas = document.createElement('canvas');
  canvas.width = ${WIDTH};
  canvas.height = ${HEIGHT};
  const ctx = canvas.getContext('2d');
  const cover = ctx.createLinearGradient(0, 0, ${WIDTH}, ${HEIGHT});
  cover.addColorStop(0, '#6b7f8c');
  cover.addColorStop(1, '#c9b79a');
  ctx.fillStyle = cover;
  ctx.fillRect(0, 0, ${WIDTH}, ${HEIGHT});
  ctx.fillStyle = '#2b2b2b';
  ctx.font = '64px sans-serif';
  for (let line = 0; line < 12; line++) ctx.fillText('What the author saw, and what came of it, in twelve lines.', 300, 200 + line * 84);
  const modules = ${JSON.stringify(modules.map((row) => row.map(Number)))};
  ctx.translate(${WIDTH / 2}, ${HEIGHT * 0.66});
  ctx.rotate(0.02);
  ctx.fillStyle = '#fbfbf8';
  ctx.fillRect(${-width / 2 - 200}, ${-height / 2 - 200}, ${width + 400}, ${height + 400});
  ctx.fillStyle = '#141414';
  const [wide, high] = [${width} / modules[0].length, ${height} / modules.length];
  modules.forEach((row, y) => row.forEach((dark, x) => { if (dark) ctx.fillRect(${-width / 2} + x * wide, ${-height / 2} + y * high, wide + 0.5, high + 0.5); }));
  const image = ctx.getImageData(0, 0, ${WIDTH}, ${HEIGHT});
  let seed = 457;
  for (let at = 0; at < image.data.length; at += 4) {
    seed = (Math.imul(seed, 1664525) + 1013904223) >>> 0;
    const noise = (seed >>> 28) - 8;
    for (let part = 0; part < 3; part++) image.data[at + part] += noise;
  }
  ctx.putImageData(image, 0, 0);
  return canvas.toDataURL('image/jpeg', 0.85).split(',')[1];
})()`;

/** The photos as JPEG files. */
export async function photosOf(browser: Browser, codes: Code[]): Promise<Buffer[]> {
  const context = await browser.newContext({});
  try {
    const page = await context.newPage();
    const photos: Buffer[] = [];
    for (const code of codes) photos.push(Buffer.from(await page.evaluate<string>(drawing(code)), "base64"));
    return photos;
  } finally {
    await context.close();
  }
}
