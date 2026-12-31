import { ICON_SHAPES } from './shapes';

/**
 * Iconify ids: Carbon for interface icons, `simple-icons:<slug>` for operating-system and brand marks, `anima:<name>` for
 * our own marks, `upstream:<name>` for a mark copied from its project (UI-014, UI-016).
 * The slug selects the brand; `design/bin/icons.ts` writes its art into `brand-shapes.ts` in its own colours (Lobe Icons,
 * then `logos`, then the Simple Icons shape in its brand colour), or in the text colour for a mark that is only black or white.
 */
export type IconName = keyof typeof ICON_SHAPES;

/** One SVG element of an icon: its tag, its attributes and, for a group or a gradient, its children. */
export type IconPart = readonly [tag: string, attributes: Readonly<Record<string, string>>, children?: readonly IconPart[]];

/**
 * The tile behind a colour mark that is under 3:1 on a surface: the appearances where it shows and its colour, the light
 * or the dark tile (UI-014). `design/bin/icons.ts` measures each mark against the surfaces of each palette.
 */
export interface MarkTile {
  readonly appearances: readonly ('dark' | 'light')[];
  readonly shade: 'dark' | 'light';
}

export interface IconShape {
  readonly width: number;
  readonly height: number;
  readonly parts: readonly IconPart[];
  readonly tile?: MarkTile;
  readonly monochrome?: IconShape;
}

export function iconShape(name: IconName): IconShape {
  return ICON_SHAPES[name];
}

/** The CSS value that is 1 where the tile shows and 0 where it does not: a flag of the appearance, or 1 in both. */
export function tileShown(tile: MarkTile): string {
  const [only] = tile.appearances;
  return tile.appearances.length === 1 && only !== undefined ? `var(--appearance-${only})` : '1';
}

function scopedValue(name: string, value: string, scope: string): string {
  if (name === 'id') return `${scope}-${value}`;
  if (name === 'href' && value.startsWith('#')) return `#${scope}-${value.slice(1)}`;
  return value.includes('url(#') ? value.replaceAll('url(#', `url(#${scope}-`) : value;
}

/**
 * The parts with each id, `url(#id)` and `href="#id"` prefixed by `scope`, so two copies of one mark on a page (each
 * with its own scope) do not share the ids of their gradients and clips.
 */
export function scopedParts(parts: readonly IconPart[], scope: string): readonly IconPart[] {
  return parts.map(([tag, attributes, children]) => {
    const scoped = Object.fromEntries(Object.entries(attributes).map(([name, value]) => [name, scopedValue(name, value, scope)]));
    return children === undefined ? [tag, scoped] : [tag, scoped, scopedParts(children, scope)];
  });
}
