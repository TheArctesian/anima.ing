// The tile behind a colour mark that is too faint on the surfaces of an appearance (UI-014, R-NEW-brandcolour). Pure.
import { contrastRatio } from '../contrast.ts';
import { neutralEnd, paintsOf } from './paint.ts';
import type { IconNode } from './svg.ts';

/** The light or the dark appearance. */
export type Appearance = 'dark' | 'light';

/** The light or the dark tile. */
export type Shade = 'dark' | 'light';

/** The least contrast of a mark on a surface, as for a graphic object (WCAG 1.4.11). */
export const MARK_CONTRAST = 3;

/** The surfaces of each appearance and the colours of each tile (`mark-tile-light`, `mark-tile-dark`), of each palette. */
export interface Backdrop {
  readonly surfaces: Readonly<Record<Appearance, readonly string[]>>;
  readonly tiles: Readonly<Record<Shade, readonly string[]>>;
}

/** Where a mark gets its tile and which tile colour shows it best. */
export interface Tile {
  readonly appearances: readonly Appearance[];
  readonly shade: Shade;
}

function faintOn(colours: readonly string[], surfaces: readonly string[]): boolean {
  return colours.some((colour) => surfaces.some((surface) => contrastRatio(colour, surface) < MARK_CONTRAST));
}

function leastContrast(colours: readonly string[], tiles: readonly string[]): number {
  return Math.min(...colours.flatMap((colour) => tiles.map((tile) => contrastRatio(colour, tile))));
}

/**
 * The tile of a colour mark: in each appearance where its main colour is under 3:1 on a surface of any palette, and in
 * the dark appearance also where it has black parts (the outline of Tux, of the PostgreSQL elephant), which vanish on a
 * dark surface. The tile takes the colour on which those colours have the most contrast. Undefined when no appearance
 * needs one.
 */
export function tileOf(icon: string, parts: readonly IconNode[], main: string, backdrop: Backdrop): Tile | undefined {
  const black = [...new Set(paintsOf(icon, parts).map((paint) => paint.colour))].filter((colour) => neutralEnd(colour) === 'dark');
  const checked: Record<Appearance, string[]> = { dark: [main, ...black], light: [main] };
  const appearances = (['dark', 'light'] as const).filter((appearance) => faintOn(checked[appearance], backdrop.surfaces[appearance]));
  if (appearances.length === 0) return undefined;
  const colours = [...new Set(appearances.flatMap((appearance) => checked[appearance]))];
  const shade = leastContrast(colours, backdrop.tiles.light) >= leastContrast(colours, backdrop.tiles.dark) ? 'light' : 'dark';
  return { appearances, shade };
}
