import { ICON_SHAPES } from './shapes';

/**
 * Iconify ids: Carbon for interface icons, `simple-icons:<slug>` for operating-system and brand marks (UI-014, UI-016).
 * The slug selects the brand; `design/bin/icons.ts` writes its art into `shapes.ts` in its own colours (Lobe Icons, then
 * `logos`, then the Simple Icons shape in its brand colour), or in the text colour for a mark that is only black or white.
 */
export type IconName = keyof typeof ICON_SHAPES;

/** One SVG element of an icon: its tag, its attributes and, for a group or a gradient, its children. */
export type IconPart = readonly [tag: string, attributes: Readonly<Record<string, string>>, children?: readonly IconPart[]];

export interface IconShape {
  readonly width: number;
  readonly height: number;
  readonly parts: readonly IconPart[];
}

export function iconShape(name: IconName): IconShape {
  return ICON_SHAPES[name];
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
