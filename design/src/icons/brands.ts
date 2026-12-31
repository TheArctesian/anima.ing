// The art of a brand mark in its own colours, from the first source that has the brand (UI-014, R-543). Pure.
import { iconifyIcon, type IconSet } from './iconify.ts';
import { DEFAULT_FILL, inTextColour, isMono, mainColour, reliesOnDefaultFill } from './paint.ts';
import { squared, withLocalIds, type IconShape } from './shape.ts';
import { parseSvg, type IconNode } from './svg.ts';

/** Where the art of a mark comes from, in the order of UI-014. */
export type BrandSource = 'lobe' | 'logos' | 'simple-icons';

/**
 * The Simple Icons slugs that Lobe Icons has a colour mark for, and the name of that mark (`icons/<name>.svg` of
 * `@lobehub/icons-static-svg`). Reviewed by hand: each is the square mark, not a word mark.
 */
export const LOBE_MARKS: Readonly<Record<string, string>> = {
  amazonwebservices: 'aws-color',
  claude: 'claude-color',
  cloudflare: 'cloudflare-color',
  deepseek: 'deepseek-color',
  google: 'google-color',
  googlecloud: 'googlecloud-color',
  huggingface: 'huggingface-color',
  meta: 'meta-color',
  microsoft: 'microsoft-color',
  microsoftazure: 'azure-color',
  minimax: 'minimax-color',
  mistralai: 'mistral-color',
  n8n: 'n8n-color',
  nvidia: 'nvidia-color',
  qwen: 'qwen-color',
  searxng: 'searxng-color',
};

/**
 * The Simple Icons slugs that the Iconify set `logos` has a mark for, and its name there. Reviewed by hand: the mark of
 * the same brand, the icon and not the word mark (so not `ghost` or `ibm`, which are word marks in `logos`, and not
 * `suse`, `kde`, `calibre` or `zigbee`, which are other brands than openSUSE, KDE neon, Calibre-Web and Zigbee2MQTT).
 */
export const LOGOS_MARKS: Readonly<Record<string, string>> = {
  apple: 'apple',
  archlinux: 'archlinux',
  centos: 'centos-icon',
  crystal: 'crystal',
  debian: 'debian',
  digitalocean: 'digital-ocean-icon',
  elementary: 'elementary',
  fedora: 'fedora',
  freebsd: 'freebsd',
  github: 'github-icon',
  gitlab: 'gitlab-icon',
  grafana: 'grafana',
  influxdb: 'influxdb-icon',
  jenkins: 'jenkins',
  linux: 'linux-tux',
  linuxmint: 'linux-mint',
  manjaro: 'manjaro',
  mariadb: 'mariadb-icon',
  mongodb: 'mongodb-icon',
  mysql: 'mysql-icon',
  nginx: 'nginx',
  ollama: 'ollama',
  openai: 'openai-icon',
  postgresql: 'postgresql',
  prometheus: 'prometheus',
  rabbitmq: 'rabbitmq-icon',
  raspberrypi: 'raspberry-pi',
  redhat: 'redhat-icon',
  redis: 'redis',
  rockylinux: 'rocky-linux-icon',
  traefikproxy: 'traefik-proxy-icon',
  ubuntu: 'ubuntu',
  vercel: 'vercel-icon',
  voidlinux: 'void',
  vultr: 'vultr-icon',
  windows: 'microsoft-windows-icon',
  wordpress: 'wordpress-icon',
  zorin: 'zorin-os',
};

/** Slugs that the pinned Simple Icons data no longer lists (it removed IBM): no brand colour, so the text colour. */
export const WITHOUT_BRAND_COLOUR: ReadonlySet<string> = new Set(['ibm']);

/** The pinned inputs: the Lobe files by name, the two Iconify sets and the brand colour of each Simple Icons slug. */
export interface BrandSources {
  readonly lobe: ReadonlyMap<string, string>;
  readonly logos: IconSet;
  readonly simpleIcons: IconSet;
  readonly brandColours: ReadonlyMap<string, string>;
}

/** The art of one mark, where it came from, whether it is drawn in the text colour, and the colour that draws most of it. */
export interface BrandMark {
  readonly shape: IconShape;
  readonly source: BrandSource;
  readonly mono: boolean;
  readonly main: string | undefined;
}

/** A slug that no source has, or a reviewed name whose file is not in the pinned package. */
export class MissingMarkError extends Error {
  constructor(readonly slug: string, reason: string) {
    super(`simple-icons:${slug}: ${reason}`);
    this.name = 'MissingMarkError';
  }
}

/** The elements of a Simple Icons shape or a Carbon icon, without the `fill="currentColor"` the set writes on each. */
export function withoutCurrentColour(nodes: readonly IconNode[]): IconNode[] {
  return nodes.map(([tag, attributes, children]) => {
    const kept = Object.fromEntries(Object.entries(attributes).filter(([name, value]) => !(name === 'fill' && value === 'currentColor')));
    return children === undefined ? [tag, kept] : [tag, kept, withoutCurrentColour(children)];
  });
}

function viewBoxOf(slug: string, markup: string) {
  const values = /<svg\b[^>]*\bviewBox="([^"]+)"/.exec(markup)?.[1]?.trim().split(/[\s,]+/).map(Number);
  const [left = NaN, top = NaN, width = NaN, height = NaN] = values ?? [];
  if ([left, top, width, height].some(Number.isNaN)) throw new MissingMarkError(slug, 'the Lobe file has no view box');
  return { left, top, width, height };
}

function sourceArt(slug: string, sources: BrandSources) {
  const lobeName = LOBE_MARKS[slug];
  if (lobeName !== undefined) {
    const markup = sources.lobe.get(lobeName);
    if (markup === undefined) throw new MissingMarkError(slug, `Lobe Icons has no ${lobeName}.svg`);
    return { source: 'lobe' as const, box: viewBoxOf(slug, markup), parts: parseSvg(`lobe:${lobeName}`, markup) };
  }
  const logosName = LOGOS_MARKS[slug];
  if (logosName !== undefined) {
    const icon = iconifyIcon(sources.logos, logosName);
    if (icon === undefined) throw new MissingMarkError(slug, `logos has no ${logosName}`);
    return { source: 'logos' as const, box: icon.box, parts: parseSvg(`logos:${logosName}`, icon.body) };
  }
  const icon = iconifyIcon(sources.simpleIcons, slug);
  if (icon === undefined) throw new MissingMarkError(slug, 'Simple Icons has no such slug');
  const parts = withoutCurrentColour(parseSvg(`simple-icons:${slug}`, icon.body));
  const hex = sources.brandColours.get(slug);
  if (hex === undefined && !WITHOUT_BRAND_COLOUR.has(slug)) throw new MissingMarkError(slug, 'the Simple Icons data has no brand colour');
  return { source: 'simple-icons' as const, box: icon.box, parts: hex === undefined ? parts : [['g', { fill: `#${hex}` }, parts] as IconNode] };
}

/**
 * The mark of one Simple Icons slug: the colour mark of Lobe Icons, else of `logos`, else the Simple Icons shape in its
 * brand colour. A mark that is only black or only white is drawn in the text colour, so it shows in both appearances.
 */
export function brandMark(slug: string, sources: BrandSources): BrandMark {
  const { source, box, parts } = sourceArt(slug, sources);
  const id = `simple-icons:${slug}`;
  const local = withLocalIds(id, parts);
  if (isMono(id, local)) return { shape: squared(box, inTextColour(id, local)), source, mono: true, main: undefined };
  const filled: IconNode[] = reliesOnDefaultFill(local) ? [['g', { fill: DEFAULT_FILL }, local]] : local;
  return { shape: squared(box, filled), source, mono: false, main: mainColour(id, local) };
}
