// Reads the SVG markup of one icon into a small tree of safe, static elements (UI-014, UI-016). Pure.

/** One SVG element: its tag, its attributes and, for a container, its children. */
export type IconNode = readonly [tag: string, attributes: Readonly<Record<string, string>>, children?: readonly IconNode[]];

/** Markup that is not safe static SVG, or that this reader does not know: the icon needs a review. */
export class UnsafeSvgError extends Error {
  constructor(
    readonly icon: string,
    readonly reason: string,
  ) {
    super(`${icon}: ${reason}`);
    this.name = 'UnsafeSvgError';
  }
}

/** The elements an icon may hold. Nothing here runs code, loads a file or holds text. */
const ELEMENTS = new Set([
  'g', 'path', 'circle', 'ellipse', 'rect', 'polygon', 'polyline', 'line', 'defs', 'use',
  'linearGradient', 'radialGradient', 'stop', 'clipPath', 'mask',
  'filter', 'feOffset', 'feGaussianBlur', 'feColorMatrix', 'feBlend', 'feComposite', 'feFlood', 'feMerge', 'feMergeNode',
]);

/** Elements that only describe the icon; they are left out with their content. */
const DESCRIPTIONS = new Set(['title', 'desc', 'metadata']);

/** The attributes an icon element may carry; `href` is checked again for a local target. */
const ATTRIBUTES = new Set([
  'd', 'cx', 'cy', 'r', 'rx', 'ry', 'x', 'y', 'x1', 'x2', 'y1', 'y2', 'width', 'height', 'points', 'transform',
  'fill', 'fill-rule', 'fill-opacity', 'opacity', 'clip-path', 'clip-rule', 'mask', 'filter', 'id', 'href',
  'stroke', 'stroke-width', 'stroke-linecap', 'stroke-linejoin', 'stroke-miterlimit', 'stroke-opacity',
  'stroke-dasharray', 'stroke-dashoffset', 'offset', 'stop-color', 'stop-opacity',
  'gradientUnits', 'gradientTransform', 'spreadMethod', 'fx', 'fy', 'fr', 'clipPathUnits', 'maskUnits', 'maskContentUnits',
  'filterUnits', 'color-interpolation-filters', 'in', 'in2', 'result', 'stdDeviation', 'dx', 'dy', 'mode', 'operator',
  'values', 'type', 'k1', 'k2', 'k3', 'k4', 'flood-color', 'flood-opacity',
]);

/** Attributes that say nothing about the drawing (XML name spaces); they are left out. */
const IGNORED_ATTRIBUTE = /^xmlns(:|$)|^data-|^class$/;

const TOKEN =
  /<!--[\s\S]*?-->|<\?[\s\S]*?\?>|<(\/?)([A-Za-z][\w:.-]*)((?:\s+[\w:.-]+\s*=\s*(?:"[^"]*"|'[^']*'))*)\s*(\/?)>|([^<]+)/g;
const ATTRIBUTE = /([\w:.-]+)\s*=\s*(?:"([^"]*)"|'([^']*)')/g;
const ENTITIES: Readonly<Record<string, string>> = { amp: '&', lt: '<', gt: '>', quot: '"', apos: "'" };

function decoded(value: string): string {
  return value.replaceAll(/&(#x[0-9a-f]+|#\d+|[a-z]+);/gi, (entity, name: string) => {
    if (name.startsWith('#x') || name.startsWith('#X')) return String.fromCodePoint(parseInt(name.slice(2), 16));
    if (name.startsWith('#')) return String.fromCodePoint(parseInt(name.slice(1), 10));
    return ENTITIES[name] ?? entity;
  });
}

/** A value that names something outside the icon, or code: refused. Only `url(#id)` and `#id` may point. */
function checkedValue(icon: string, name: string, value: string): string {
  if (/javascript:|data:|expression\(/i.test(value)) throw new UnsafeSvgError(icon, `${name} holds code or a data URL`);
  for (const [, target = ''] of value.matchAll(/url\(\s*([^)]*)\)/g)) {
    if (!/^#[\w.-]+$/.test(target)) throw new UnsafeSvgError(icon, `${name} points outside the icon: url(${target})`);
  }
  if (name === 'href' && !/^#[\w.-]+$/.test(value)) throw new UnsafeSvgError(icon, `href points outside the icon: ${value}`);
  return value;
}

function attributesOf(icon: string, tag: string, source: string): Record<string, string> {
  const attributes: Record<string, string> = {};
  for (const [, raw = '', double, single] of source.matchAll(ATTRIBUTE)) {
    const name = raw === 'xlink:href' ? 'href' : raw;
    if (IGNORED_ATTRIBUTE.test(name)) continue;
    if (!ATTRIBUTES.has(name)) throw new UnsafeSvgError(icon, `<${tag}> has the attribute ${raw}, which is not allowed`);
    attributes[name] = checkedValue(icon, name, decoded(double ?? single ?? ''));
  }
  return attributes;
}

interface Open {
  readonly tag: string;
  readonly attributes: Record<string, string>;
  readonly children: IconNode[];
  readonly kept: boolean;
}

function node(open: Open): IconNode {
  return open.children.length === 0 ? [open.tag, open.attributes] : [open.tag, open.attributes, open.children];
}

/** The opening of one element: a kept element, a description to leave out, or the root `<svg>`. */
function opened(icon: string, tag: string, attributes: string, parentKept: boolean): Open {
  if (DESCRIPTIONS.has(tag) || !parentKept) return { tag, attributes: {}, children: [], kept: false };
  if (!ELEMENTS.has(tag)) throw new UnsafeSvgError(icon, `the element <${tag}> is not allowed`);
  return { tag, attributes: attributesOf(icon, tag, attributes), children: [], kept: true };
}

function top(stack: readonly Open[]): Open {
  const open = stack.at(-1);
  if (open === undefined) throw new Error('the root of the icon is always open');
  return open;
}

/** One token of the markup: text, a comment, an opening, a closing or a self-closing element. */
function consume(icon: string, stack: Open[], match: RegExpMatchArray): void {
  const [, closing, tag = '', attributes = '', selfClosing, text] = match;
  const parent = top(stack);
  if (text !== undefined) {
    if (parent.kept && text.trim() !== '') throw new UnsafeSvgError(icon, `text outside a title: ${text.trim()}`);
    return;
  }
  if (tag === '') return;
  if (closing === '/') {
    if (parent.tag !== tag || stack.length === 1) throw new UnsafeSvgError(icon, `</${tag}> closes nothing`);
    stack.pop();
    if (parent.kept) top(stack).children.push(node(parent));
    return;
  }
  const element = opened(icon, tag, attributes, parent.kept);
  if (selfClosing !== '/') stack.push(element);
  else if (element.kept) parent.children.push(node(element));
}

/**
 * The elements of an icon body (the inside of an `<svg>`), or of a whole SVG file whose root `<svg>` is left out. Each
 * element and attribute must be on the lists above; text is allowed only inside a title or a description.
 */
export function parseSvg(icon: string, markup: string): IconNode[] {
  const body = markup.replace(/^\s*(?:<\?[\s\S]*?\?>\s*)?<svg\b[^>]*>([\s\S]*)<\/svg>\s*$/, '$1');
  const root: Open = { tag: '', attributes: {}, children: [], kept: true };
  const stack: Open[] = [root];
  let position = 0;
  for (const match of body.matchAll(TOKEN)) {
    if (match.index !== position) throw new UnsafeSvgError(icon, `markup it cannot read at ${String(position)}`);
    position += match[0].length;
    consume(icon, stack, match);
  }
  if (position !== body.length || stack.length !== 1) throw new UnsafeSvgError(icon, 'markup that does not close');
  return root.children;
}
