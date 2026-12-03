// One icon of an Iconify JSON set (`icons.json` of an `@iconify-json/*` package). Pure.
import type { ViewBox } from './shape.ts';

interface IconifyIcon {
  readonly body: string;
  readonly left?: number;
  readonly top?: number;
  readonly width?: number;
  readonly height?: number;
}

/** The parts of `icons.json` that the generator reads. */
export interface IconSet {
  readonly width?: number;
  readonly height?: number;
  readonly icons: Readonly<Record<string, IconifyIcon>>;
  readonly aliases?: Readonly<Record<string, { readonly parent: string }>>;
}

/** The body and the box of one icon by its name or an alias of it, or undefined when the set does not have it. */
export function iconifyIcon(set: IconSet, name: string): { readonly box: ViewBox; readonly body: string } | undefined {
  const icon = set.icons[name] ?? set.icons[set.aliases?.[name]?.parent ?? ''];
  if (icon === undefined) return undefined;
  const box = {
    left: icon.left ?? 0,
    top: icon.top ?? 0,
    width: icon.width ?? set.width ?? 16,
    height: icon.height ?? set.height ?? 16,
  };
  return { box, body: icon.body };
}
