// The terminal of the byte budget in `crates/anima-gateway/tests/it/frames/budget.rs`: 80 columns, 25 lines, two colours, with the same
// words, so that both counts are of the same lines (pure).
import type { Colours } from "../desktop.ts";

const CELL = { width: 8, height: 16 };
const COLUMNS = 80;
const PAPER = 0x2e3440;
const INK = 0xd8dee9;
const SEED = 0x9e3779b97f4a7c15n;

export const LINES = 25;
export const LINE_HEIGHT = CELL.height;
/** The window of the terminal on the device's screen. */
export const TERMINAL = { x: 40, y: 40, width: COLUMNS * CELL.width, height: LINES * CELL.height };

/** The character of each cell, 0 for a space. */
export type Line = number[];

/** The first `count` lines that the terminal prints. */
export function printed(count: number): Line[] {
  let state = SEED;
  const next = (below: number): number => {
    state ^= BigInt.asUintN(64, state << 13n);
    state ^= state >> 7n;
    state ^= BigInt.asUintN(64, state << 17n);
    return Number(state % BigInt(below));
  };
  return Array.from({ length: count }, () => {
    const length = 20 + next(50);
    return Array.from({ length: COLUMNS }, (_, column) => column < length && next(6) !== 0 ? 1 + next(40) : 0);
  });
}

function hasInk(character: number, x: number, y: number): boolean {
  const inside = x >= 1 && x < 7 && y >= 3 && y < 13;
  return character !== 0 && inside && (character * 31 + x * 7 + y * 13 + x * y) % 3 === 0;
}

/** The pixels of `lines`, the first of them at the top of the window. */
export const terminal = (lines: Line[]): Colours => (x, y) => {
  const [left, top] = [x - TERMINAL.x, y - TERMINAL.y];
  const character = lines[Math.floor(top / CELL.height)]?.[Math.floor(left / CELL.width)] ?? 0;
  return hasInk(character, left % CELL.width, top % CELL.height) ? INK : PAPER;
};
