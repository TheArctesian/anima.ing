/**
 * Writes `shapes.ts` and `brand-shapes.ts` in `apps/client/src/lib/icons`: the SVG of every Carbon icon and of every
 * brand mark that the client names (UI-014, UI-016). The client names an icon by its Iconify id in quotes, for example 'carbon:chip'; this script finds each one
 * in `apps/client/src` and copies its elements from the pinned packages, so the client holds only icons in use. A
 * `simple-icons:<slug>` id names a brand; its art comes from the first source that has the brand (Lobe Icons, then
 * `logos`, then the Simple Icons shape in its brand colour; `design/src/icons/brands.ts`). An `anima:<name>` id names one
 * of our own marks, `design/brand/marks/<name>.svg`; an `upstream:<name>` id names a mark copied from its project with
 * its licence, `design/brand/upstream/<name>.svg`, for a brand that no package has.
 *
 *   bun bin/icons.ts <carbon icons.json> <simple-icons icons.json> <logos icons.json> <simple-icons.json> <lobe icons/>
 *
 * The inputs come from the npm packages named in SOURCES, at those exact versions: `icons.json` of the three Iconify
 * sets, `data/simple-icons.json` of `simple-icons` (the brand colours) and the folder `icons/` of
 * `@lobehub/icons-static-svg`.
 */
import { readdirSync, readFileSync, writeFileSync } from 'node:fs';
import { join, relative } from 'node:path';
import { brandMark, LOBE_MARKS, withoutCurrentColour, type BrandMark, type BrandSource } from '../src/icons/brands.ts';
import { mainColour } from '../src/icons/paint.ts';
import { iconifyIcon, type IconSet } from '../src/icons/iconify.ts';
import { squared, withLocalIds, type IconShape } from '../src/icons/shape.ts';
import { parseSvg } from '../src/icons/svg.ts';
import { tileOf, type Backdrop, type Tile } from '../src/icons/tile.ts';
import { loadPalettes, loadTokens } from '../src/load.ts';

const SOURCES = [
  { package: '@iconify-json/carbon@1.2.29', licence: 'Apache-2.0, IBM' },
  { package: '@lobehub/icons-static-svg@1.107.0', licence: 'MIT, LobeHub' },
  { package: '@iconify-json/logos@1.2.21', licence: 'CC0-1.0, Gil Barbara' },
  { package: '@iconify-json/simple-icons@1.2.101', licence: 'CC0-1.0, Simple Icons Collaborators' },
  { package: 'simple-icons@16.36.0', licence: 'CC0-1.0, Simple Icons Collaborators; the brand colours' },
] as const;

const repository = join(import.meta.dir, '..', '..');
const clientSource = join(repository, 'apps', 'client', 'src');
const target = join(clientSource, 'lib', 'icons', 'shapes.ts');
const brandTarget = join(clientSource, 'lib', 'icons', 'brand-shapes.ts');
const ICON_ID = /['"`](carbon|simple-icons|anima|upstream):([a-z0-9]+(?:-[a-z0-9]+)*)['"`]/g;
/** The folder of each mark that is a file of this repository: ours (`anima:`) and those copied from their project (`upstream:`). */
const MARK_FOLDERS = {
  anima: join(repository, 'design', 'brand', 'marks'),
  upstream: join(repository, 'design', 'brand', 'upstream'),
} as const;

function sourceFiles(directory: string): string[] {
  return readdirSync(directory, { withFileTypes: true }).flatMap((entry) => {
    const path = join(directory, entry.name);
    if (entry.isDirectory()) return sourceFiles(path);
    return /\.(ts|svelte)$/.test(entry.name) && path !== target && path !== brandTarget ? [path] : [];
  });
}

function namedIcons(): string[] {
  const ids = new Set<string>();
  for (const file of sourceFiles(clientSource)) {
    for (const match of readFileSync(file, 'utf8').matchAll(ICON_ID)) ids.add(`${match[1]}:${match[2]}`);
  }
  return [...ids].sort();
}

function json<T>(path: string): T {
  return JSON.parse(readFileSync(path, 'utf8')) as T;
}

const [carbonPath, simplePath, logosPath, brandColoursPath, lobeFolder] = process.argv.slice(2);
if (carbonPath === undefined || simplePath === undefined || logosPath === undefined || brandColoursPath === undefined || lobeFolder === undefined) {
  console.error('usage: bun bin/icons.ts <carbon icons.json> <simple-icons icons.json> <logos icons.json> <simple-icons.json> <lobe icons/>');
  process.exit(2);
}
const carbon = json<IconSet>(carbonPath);
const sources = {
  lobe: new Map(Object.values(LOBE_MARKS).map((name) => [name, readFileSync(join(lobeFolder, `${name}.svg`), 'utf8')])),
  logos: json<IconSet>(logosPath),
  simpleIcons: json<IconSet>(simplePath),
  brandColours: new Map(json<{ slug: string; hex: string }[]>(brandColoursPath).map(({ slug, hex }) => [slug, hex])),
};

/** The surfaces (sunken, base, raised) and the tile colours of the default palette in each appearance (UI-023, UI-014). */
async function backdrop(): Promise<Backdrop> {
  const tokensDir = join(repository, 'design', 'tokens');
  const palette = loadPalettes(tokensDir).find((candidate) => candidate.default)?.id;
  const roles = (await loadTokens(tokensDir)).filter((token) => token.palette === palette);
  const colours = (pattern: RegExp, appearance: 'dark' | 'light') =>
    roles.filter((token) => pattern.test(token.name)).map((token) => String(appearance === 'light' && token.light !== undefined ? token.light.value : token.value));
  const surfaces = /^surface-(sunken|base|raised)$/;
  return {
    surfaces: { dark: colours(surfaces, 'dark'), light: colours(surfaces, 'light') },
    tiles: { dark: colours(/^mark-tile-dark$/, 'dark'), light: colours(/^mark-tile-light$/, 'dark') },
  };
}
const surroundings = await backdrop();

const counts: Record<BrandSource | 'anima' | 'upstream' | 'mono' | 'tiled', number> = { lobe: 0, logos: 0, 'simple-icons': 0, anima: 0, upstream: 0, mono: 0, tiled: 0 };
const osIcons = new Set(['os.ts', 'distribution.ts'].flatMap((file) =>
  [...readFileSync(join(clientSource, 'lib', 'devices', 'os', file), 'utf8').matchAll(ICON_ID)].map(([, prefix, name]) => `${prefix}:${name}`),
));

function monochrome(id: string, name: string): IconShape {
  if (id === 'upstream:bazzite') {
    const markup = readFileSync(join(MARK_FOLDERS.upstream, 'bazzite-mono.svg'), 'utf8');
    return squared(ownBox(id, markup), parseSvg(id, markup));
  }
  const icon = iconifyIcon(sources.simpleIcons, name);
  if (icon === undefined) throw new Error(`${id} has no monochrome artwork`);
  return squared(icon.box, withoutCurrentColour(parseSvg(id, icon.body)));
}

function shape(id: string): IconShape & { tile?: Tile; monochrome?: IconShape } {
  const [prefix, name = ''] = id.split(':');
  if (prefix === 'carbon') {
    const icon = iconifyIcon(carbon, name);
    if (icon === undefined) throw new Error(`${id} is not in ${SOURCES[0].package}`);
    return squared(icon.box, withoutCurrentColour(parseSvg(id, icon.body)));
  }
  if (prefix === 'anima' || prefix === 'upstream') {
    const markup = readFileSync(join(MARK_FOLDERS[prefix], `${name}.svg`), 'utf8');
    const parts = withLocalIds(id, parseSvg(id, markup));
    const own = squared(ownBox(id, markup), parts);
    if (osIcons.has(id) && id !== 'anima:os' && id !== 'upstream:bazzite') {
      counts[prefix] += 1;
      counts.mono += 1;
      return own;
    }
    const mark = tiled(id, { shape: own, source: prefix, mono: false, main: mainColour(id, parts) });
    if (id === 'anima:os') {
      const mono = markup.replace(/fill="#[a-f0-9]{6}"/gi, 'fill="currentColor"');
      return { ...mark, monochrome: squared(ownBox(id, mono), parseSvg(id, mono)) };
    }
    return id === 'upstream:bazzite' ? { ...mark, monochrome: monochrome(id, name) } : mark;
  }
  const mark = brandMark(name, sources);
  if (mark.mono) counts.mono += 1;
  const coloured = tiled(id, mark);
  return osIcons.has(id) ? { ...coloured, monochrome: monochrome(id, name) } : coloured;
}

/** The shape of a mark with its tile, where a surface of the default palette makes it faint (UI-014). */
function tiled(id: string, mark: Pick<BrandMark, 'shape' | 'mono' | 'main'> & { readonly source: BrandSource | 'anima' | 'upstream' }): IconShape & { tile?: Tile } {
  counts[mark.source] += 1;
  const tile = mark.main === undefined || mark.mono ? undefined : tileOf(id, mark.shape.parts, mark.main, surroundings);
  if (tile === undefined) return mark.shape;
  counts.tiled += 1;
  return { ...mark.shape, tile };
}

/** The view box of a mark that is a file of this repository. */
function ownBox(id: string, markup: string) {
  const [left = NaN, top = NaN, width = NaN, height = NaN] = /<svg\b[^>]*\bviewBox="([^"]+)"/.exec(markup)?.[1]?.trim().split(/[\s,]+/).map(Number) ?? [];
  if ([left, top, width, height].some(Number.isNaN)) throw new Error(`${id}: the mark has no view box`);
  return { left, top, width, height };
}

const ids = namedIcons();
const entries = (named: readonly string[]) => named.map((id) => `  '${id}': ${JSON.stringify(shape(id))},`).join('\n');
const [interfaceIds, brandIds] = [ids.filter((id) => id.startsWith('carbon:')), ids.filter((id) => !id.startsWith('carbon:'))];
const header = [
  `// Generated by design/bin/icons.ts from ${relative(repository, clientSource)}; do not edit (UI-014, UI-016).`,
  ...SOURCES.map((source) => `// ${source.package} (${source.licence})`),
];
writeFileSync(brandTarget, `${header.join('\n')}\nexport const BRAND_SHAPES = {\n${entries(brandIds)}\n} as const;\n`);
writeFileSync(target, `${header.join('\n')}\nimport { BRAND_SHAPES } from './brand-shapes';\n\nexport const ICON_SHAPES = {\n  ...BRAND_SHAPES,\n${entries(interfaceIds)}\n} as const;\n`);
console.log(`${String(ids.length)} icons → ${relative(repository, target)} and ${relative(repository, brandTarget)}; brand marks by source: ${JSON.stringify(counts)}`);
