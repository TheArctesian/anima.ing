// The shape of one icon as the client draws it: a square view box and short local ids (UI-016). Pure.
import { UnsafeSvgError, type IconNode } from './svg.ts';

/** An icon in the generated table: a square view box of `width` by `height` and its elements. */
export interface IconShape {
  readonly width: number;
  readonly height: number;
  readonly parts: readonly IconNode[];
}

/** The box of the source art: its origin and its size. */
export interface ViewBox {
  readonly left: number;
  readonly top: number;
  readonly width: number;
  readonly height: number;
}

function rounded(value: number): string {
  return String(Math.round(value * 1000) / 1000);
}

/** The art in a square box as large as its longer side, centred, so every icon keeps one width (UI-014). */
export function squared(box: ViewBox, parts: readonly IconNode[]): IconShape {
  const side = Math.max(box.width, box.height);
  const dx = (side - box.width) / 2 - box.left;
  const dy = (side - box.height) / 2 - box.top;
  if (dx === 0 && dy === 0) return { width: side, height: side, parts };
  return { width: side, height: side, parts: [['g', { transform: `translate(${rounded(dx)} ${rounded(dy)})` }, parts]] };
}

function ids(nodes: readonly IconNode[]): string[] {
  return nodes.flatMap(([, attributes, children = []]) => [...(attributes.id === undefined ? [] : [attributes.id]), ...ids(children)]);
}

function renamed(icon: string, nodes: readonly IconNode[], names: ReadonlyMap<string, string>): IconNode[] {
  const local = (id: string) => {
    const name = names.get(id);
    if (name === undefined) throw new UnsafeSvgError(icon, `a reference to #${id}, which the icon does not hold`);
    return name;
  };
  return nodes.map(([tag, attributes, children]) => {
    const entries = Object.entries(attributes).map(([name, value]): [string, string] => {
      if (name === 'id') return [name, local(value)];
      if (name === 'href') return [name, `#${local(value.slice(1))}`];
      return [name, value.replaceAll(/url\(#([\w.-]+)\)/g, (_, id: string) => `url(#${local(id)})`)];
    });
    const out = Object.fromEntries(entries);
    return children === undefined ? [tag, out] : [tag, out, renamed(icon, children, names)];
  });
}

/**
 * The elements with each id renamed to a short one (`i0`, `i1`, ...) and each `url(#id)` and `href="#id"` changed to
 * match. The client adds a prefix of its own to each, so two copies of one mark on a page do not share an id.
 */
export function withLocalIds(icon: string, nodes: readonly IconNode[]): IconNode[] {
  const found = ids(nodes);
  if (new Set(found).size !== found.length) throw new UnsafeSvgError(icon, 'two elements share one id');
  return renamed(icon, nodes, new Map(found.map((id, index) => [id, `i${String(index)}`])));
}
