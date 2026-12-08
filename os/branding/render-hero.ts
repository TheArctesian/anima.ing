// Render the existing anima-site hero at rest; do not recreate its particle geometry.
// Usage: bun render-hero.ts /path/to/anima-site > /tmp/anima-hero.svg
//        bun render-hero.ts /path/to/anima-site --particles > os/console/hero-points.js
// The points file is the format that os/console/hero-motion.js reads (OS3-R19): one colour in
// window.AnimaHeroInk with alpha in 16 steps, and [x, y, size, shade] with whole-pixel x and y,
// size to 0.1 px and shade as the index into the ink.
import { pathToFileURL } from "node:url";
const source = process.argv[2];
if (!source) throw new Error("Pass the anima-site checkout path");
const { ParticleField } = await import(pathToFileURL(`${source}/src/lib/story/field.ts`).href);
Object.assign(globalThis, { devicePixelRatio: 2, innerWidth: 1920, innerHeight: 1080 });
const SHADES = 15;
let rectangles: string[] = [];
let particles: [number, number, number, string][] = [];
const context = {
  fillStyle: "",
  clearRect() { rectangles = []; particles = []; },
  fillRect(x: number, y: number, width: number, height: number) {
    particles.push([Number(x.toFixed(2)), Number(y.toFixed(2)), Number(width.toFixed(2)), this.fillStyle]);
    rectangles.push(`<rect x="${x.toFixed(2)}" y="${y.toFixed(2)}" width="${width.toFixed(2)}" height="${height.toFixed(2)}" fill="${this.fillStyle}"/>`);
  },
};
const canvas = { clientWidth: 1920, clientHeight: 1080, getContext: () => context };
let seed = 20261120;
const random = () => { seed = (1664525 * seed + 1013904223) >>> 0; return seed / 4294967296; };
const field = new ParticleField(canvas, random);
field.layout([{ x: 560, y: 90, width: 800, height: 800 }], 1);
field.draw(0, 0, { x: 0, y: 0 }, true);

/** Round the exact binary value half to even, so the committed points file regenerates byte for byte. */
function rounded(value: number, digits: number): number {
  const [whole, fraction] = Math.abs(value).toFixed(40).split(".");
  const kept = BigInt(whole + fraction.slice(0, digits));
  const rest = fraction.slice(digits);
  const half = "5".padEnd(rest.length, "0");
  const up = rest > half || (rest === half && kept % 2n === 1n);
  return Math.sign(value) * Number(kept + (up ? 1n : 0n)) / 10 ** digits;
}

function points(): string {
  const split = particles.map(([x, y, size, fill]) => {
    const comma = fill.lastIndexOf(",");
    return { x, y, size, colour: fill.slice(0, comma), alpha: Number(fill.slice(comma + 1, -1)) };
  });
  const colours = new Set(split.map(({ colour }) => colour));
  if (colours.size !== 1) throw new Error(`The console hero takes one colour; the field drew ${colours.size}`);
  const [colour] = colours;
  const ink = Array.from({ length: SHADES + 1 }, (_, shade) => `${colour},${(shade / SHADES).toFixed(2)})`);
  const quantised = split.map(({ x, y, size, alpha }) => [rounded(x, 0), rounded(y, 0), rounded(size, 1), rounded(alpha * SHADES, 0)]);
  return [
    "// Derived from the approved anima-site hero (os/branding/render-hero.ts): one colour, alpha in 16 steps, whole pixels.",
    `window.AnimaHeroInk=${JSON.stringify(ink)};`,
    `window.AnimaHeroPoints=${JSON.stringify(quantised)};`,
  ].join("\n");
}

if (process.argv.includes("--particles")) console.log(points());
else console.log(`<svg xmlns="http://www.w3.org/2000/svg" width="3840" height="2160" viewBox="0 0 3840 2160"><rect width="3840" height="2160" fill="#1B1D21"/>${rectangles.join("")}<text x="1920" y="1850" text-anchor="middle" fill="#ECEFF4" font-family="DejaVu Sans,sans-serif" font-size="72">Anima.ing</text></svg>`);
