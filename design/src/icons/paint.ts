// The colours of a brand mark: whether it is only black or white, and its main colour (UI-014). Pure.
import type { IconNode } from './svg.ts';

/** A paint value this reader does not know (a colour function, an unlisted colour name): the mark needs a review. */
export class UnknownPaintError extends Error {
  constructor(
    readonly icon: string,
    readonly paint: string,
  ) {
    super(`${icon}: the paint ${paint} is not a #hex colour, a listed name, none, currentColor or url(#id)`);
    this.name = 'UnknownPaintError';
  }
}

/** A mark with both black and white parts: drawn in one text colour, its white parts would vanish. */
export class MixedMonoError extends Error {
  constructor(readonly icon: string) {
    super(`${icon}: the mark is black and white; one text colour cannot draw it`);
    this.name = 'MixedMonoError';
  }
}

const PAINT_ATTRIBUTES = ['fill', 'stroke', 'stop-color', 'flood-color'] as const;
const SHAPES = new Set(['path', 'circle', 'ellipse', 'rect', 'polygon', 'polyline']);
/** Containers whose shapes are not drawn where they stand: gradients, clips, masks and filters. */
const UNDRAWN = new Set(['defs', 'clipPath', 'mask', 'linearGradient', 'radialGradient', 'filter']);
const NAMES: Readonly<Record<string, string>> = { black: '#000000', white: '#FFFFFF', gold: '#FFD700' };
const NEUTRAL_SPREAD = 0x14;
const DARK = 0x50;
const LIGHT = 0xd0;
/** The fill of a shape that names none: black, as SVG draws it. */
export const DEFAULT_FILL = '#000000';

/** A colour as `#RRGGBB`, or undefined for a paint that is not a colour (none, currentColor, a gradient). */
export function colourOf(icon: string, paint: string): string | undefined {
  const value = paint.trim();
  if (/^(none|transparent|currentColor|url\(#[\w.-]+\))$/i.test(value)) return undefined;
  const named = NAMES[value.toLowerCase()];
  if (named !== undefined) return named;
  if (/^#[0-9a-f]{6}$/i.test(value)) return value.toUpperCase();
  if (/^#[0-9a-f]{3}$/i.test(value)) return `#${[...value.slice(1)].map((digit) => digit + digit).join('')}`.toUpperCase();
  throw new UnknownPaintError(icon, paint);
}

function channels(colour: string): [number, number, number] {
  return [1, 3, 5].map((start) => parseInt(colour.slice(start, start + 2), 16)) as [number, number, number];
}

/** Black, white or neither: a grey within a small spread of black or of white counts as that end. */
export function neutralEnd(colour: string): 'dark' | 'light' | undefined {
  const values = channels(colour);
  if (Math.max(...values) - Math.min(...values) > NEUTRAL_SPREAD) return undefined;
  if (Math.max(...values) <= DARK) return 'dark';
  return Math.min(...values) >= LIGHT ? 'light' : undefined;
}

/** One painted colour of the mark and how much it draws: the length of its path data, a proxy of its area. */
export interface Paint {
  readonly colour: string;
  readonly weight: number;
}

function weightOf([tag, attributes]: IconNode): number {
  return tag === 'path' ? (attributes.d?.length ?? 1) : 40;
}

/** Each colour the mark paints, with the fill that a shape inherits from its parents. */
export function paintsOf(icon: string, nodes: readonly IconNode[], inherited = DEFAULT_FILL, drawn = true): Paint[] {
  return nodes.flatMap((node) => {
    const [tag, attributes, children = []] = node;
    const fill = attributes.fill ?? inherited;
    const own = PAINT_ATTRIBUTES.flatMap((name) => {
      const value = name === 'fill' && SHAPES.has(tag) && drawn ? fill : attributes[name];
      const colour = value === undefined ? undefined : colourOf(icon, value);
      return colour === undefined ? [] : [{ colour, weight: weightOf(node) }];
    });
    return [...own, ...paintsOf(icon, children, fill, drawn && !UNDRAWN.has(tag))];
  });
}

/** True when each colour of the mark is black, or each is white: such a mark is drawn in the text colour (UI-014). */
export function isMono(icon: string, nodes: readonly IconNode[]): boolean {
  const ends = new Set(paintsOf(icon, nodes).map((paint) => neutralEnd(paint.colour)));
  if (ends.has(undefined)) return false;
  if (ends.size > 1) throw new MixedMonoError(icon);
  return true;
}

/** The mark with each black or white paint taken out, so it is drawn in the text colour: fills inherit it, strokes name it. */
export function inTextColour(icon: string, nodes: readonly IconNode[]): IconNode[] {
  return nodes.map(([tag, attributes, children]) => {
    const kept = Object.entries(attributes).flatMap(([name, value]): [string, string][] => {
      const colour = (PAINT_ATTRIBUTES as readonly string[]).includes(name) ? colourOf(icon, value) : undefined;
      if (colour === undefined) return [[name, value]];
      return name === 'fill' ? [] : [[name, 'currentColor']];
    });
    const attributesOut = Object.fromEntries(kept);
    return children === undefined ? [tag, attributesOut] : [tag, attributesOut, inTextColour(icon, children)];
  });
}

/** True when a drawn shape has no fill of its own or from a parent, so it relies on the default black. */
export function reliesOnDefaultFill(nodes: readonly IconNode[], filled = false): boolean {
  return nodes.some(([tag, attributes, children = []]) => {
    if (UNDRAWN.has(tag)) return false;
    const hasFill = filled || attributes.fill !== undefined;
    return (SHAPES.has(tag) && !hasFill) || reliesOnDefaultFill(children, hasFill);
  });
}

/**
 * The colour that draws most of the mark, by the length of its path data, black and white only when it has no other
 * colour (a white detail is not the colour of the brand); undefined for a mark with no colour.
 */
export function mainColour(icon: string, nodes: readonly IconNode[]): string | undefined {
  const totals = new Map<string, number>();
  for (const { colour, weight } of paintsOf(icon, nodes)) totals.set(colour, (totals.get(colour) ?? 0) + weight);
  const ranked = [...totals].sort(([, a], [, b]) => b - a).map(([colour]) => colour);
  return ranked.find((colour) => neutralEnd(colour) === undefined) ?? ranked[0];
}
