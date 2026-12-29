import { brandMark, composeImages, type BrandMark } from '$lib/brands/mark';
import type { CatalogueEntry } from './api';

/** HSE-020: the brand mark of an entry, found by its identifier, its name and the images of its Compose file. */
export function entryMark(entry: Pick<CatalogueEntry, 'id' | 'name' | 'composeFile'>): BrandMark {
  return brandMark([entry.id, entry.name], composeImages(entry.composeFile));
}

export function enumWords(value: string): string {
  const words = value.toLowerCase().replaceAll('_', ' ');
  return words.charAt(0).toUpperCase() + words.slice(1);
}

/** The last test on a machine (HOST-047). */
export function machineTest(entry: Pick<CatalogueEntry, 'lastMachineTest'>): string {
  return entry.lastMachineTest === null ? 'Not tested on a machine' : `Passed on a machine on ${entry.lastMachineTest}`;
}

export function markWords(entry: Pick<CatalogueEntry, 'marks' | 'networkPorts'>): string {
  if (entry.marks.length === 0) return 'None';
  const ports = entry.networkPorts.map((open) => `${String(open.port)} (${open.protocols.join(', ')})`);
  return entry.marks.map((mark) => (mark === 'NETWORK_PORT' && ports.length > 0 ? `Network port ${ports.join(', ')}` : enumWords(mark))).join('; ');
}

/** Tags that name a publisher, not a category (task H39). */
const PUBLISHER_TAGS: readonly string[] = ['linuxserver'];

/** Why a shell needs more than an application (OD-HOST-54). */
export const SHELL_REASON = 'Needs a password that the machine makes. It has no public route.';

/** The tier filter above the list (OD-HOST-50). */
export type TierChoice = 'ALL' | CatalogueEntry['tier'];
export type ClassChoice = 'ALL' | CatalogueEntry['class'];
export const CLASS_LABELS: Readonly<Record<ClassChoice, string>> = { ALL: 'All classes', APPLICATION: 'Applications', SHELL: 'Shells' };

export const TIER_LABELS: Readonly<Record<TierChoice, string>> = { ALL: 'All', TESTED: 'Tested by Anima', GENERATED: 'Generated' };

export function category(entry: Pick<CatalogueEntry, 'tags'>): string {
  const tag = entry.tags.find((each) => !PUBLISHER_TAGS.includes(each.toLowerCase()));
  return tag === undefined ? 'Other' : tag.charAt(0).toUpperCase() + tag.slice(1);
}

export function matches(entry: Pick<CatalogueEntry, 'id' | 'name' | 'tags'>, search: string): boolean {
  const wanted = search.trim().toLowerCase();
  if (wanted === '') return true;
  return entry.id.toLowerCase().includes(wanted) || entry.name.toLowerCase().includes(wanted) || entry.tags.some((tag) => tag.toLowerCase().includes(wanted));
}

export interface Group<Entry> {
  category: string;
  entries: Entry[];
}

export function grouped<Entry extends Pick<CatalogueEntry, 'id' | 'name' | 'tags' | 'tier' | 'class'>>(
  entries: readonly Entry[],
  search: string,
  tier: TierChoice,
  { classChoice = 'ALL', tag = '' }: { classChoice?: ClassChoice; tag?: string } = {},
): Group<Entry>[] {
  const groups = new Map<string, Entry[]>();
  const wanted = tag.trim().toLowerCase();
  for (const entry of entries) {
    if ((tier !== 'ALL' && entry.tier !== tier) || !matches(entry, search)) continue;
    if (classChoice !== 'ALL' && entry.class !== classChoice) continue;
    if (wanted !== '' && !entry.tags.some((value) => value.toLowerCase() === wanted)) continue;
    const name = category(entry);
    groups.set(name, [...(groups.get(name) ?? []), entry]);
  }
  const byName = (left: string, right: string) => left.localeCompare(right, 'en', { sensitivity: 'base' });
  return [...groups.entries()]
    .sort(([left], [right]) => byName(left, right))
    .map(([name, members]) => ({ category: name, entries: members.sort((left, right) => byName(left.name, right.name)) }));
}

export function tierCounts(entries: readonly Pick<CatalogueEntry, 'tier'>[]): Record<TierChoice, number> {
  const tested = entries.filter((entry) => entry.tier === 'TESTED').length;
  return { ALL: entries.length, TESTED: tested, GENERATED: entries.length - tested };
}

function counted(count: number, one: string, many: string): string {
  return `${String(count)} ${count === 1 ? one : many}`;
}

export function rowLine(entry: Pick<CatalogueEntry, 'version' | 'kind' | 'streams' | 'optionalParts'>): string {
  const parts = [entry.version];
  if (entry.kind !== 'APPLICATION') parts.push(enumWords(entry.kind));
  if (entry.streams.length > 0) parts.push(counted(entry.streams.length, 'stream', 'streams'));
  if (entry.optionalParts.length > 0) parts.push(counted(entry.optionalParts.length, 'optional part', 'optional parts'));
  return parts.join(' · ');
}

export function tierFact(entry: Pick<CatalogueEntry, 'origin'>): string {
  if (entry.origin !== null) return `From ${entry.origin.publisher}, data of ${entry.origin.read}.`;
  return 'Written and read by the Anima project.';
}

const FEATURED = ['uptime-kuma', 'jellyfin'] as const;

/** Local display order for recipes actually supplied by this hub. */
export function featured(entries: readonly CatalogueEntry[]): CatalogueEntry[] {
  const byId = new Map(entries.map((entry) => [entry.id, entry]));
  return FEATURED.flatMap((id) => byId.get(id) ?? []);
}

export const UNREVIEWED_NOTE = 'No person has read the settings of this entry. Read them before you install it.';

export function unreviewed(entry: Pick<CatalogueEntry, 'origin' | 'reviewedBy'>): boolean {
  return entry.origin !== null && entry.reviewedBy === null;
}

export function reviewFact(entry: Pick<CatalogueEntry, 'origin' | 'reviewedBy' | 'reviewedOn'>): string | null {
  if (entry.origin === null) return null;
  if (entry.reviewedBy === null) return 'Not reviewed';
  return `Reviewed by ${entry.reviewedBy} on ${entry.reviewedOn ?? 'an unknown day'}`;
}

/** HOST-072: how a person first signs in, as the entry says it; a value that Hosting shows says when. */
export function signInLine(entry: Pick<CatalogueEntry, 'signIn'>): string | null {
  if (entry.signIn === null) return null;
  return entry.signIn.kind === 'SHOWN_ONCE' ? `${entry.signIn.note} It is shown once after the install.` : entry.signIn.note;
}

export function protocolWords(protocols: readonly string[]): string {
  return protocols.map((protocol) => protocol.toUpperCase()).join(' and ');
}

export function partState(part: Pick<CatalogueEntry['optionalParts'][number], 'on'>): string {
  return part.on ? 'On' : 'Off by default';
}
