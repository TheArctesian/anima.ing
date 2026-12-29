import type { FileEntry } from './link/codec';

/** Names come from a device and are never trusted as paths of their own. */
export function joinPath(directory: string, name: string): string | undefined {
  if (name === '' || name === '.' || name === '..' || name.includes('/') || name.includes('\0')) return undefined;
  return directory.endsWith('/') ? `${directory}${name}` : `${directory}/${name}`;
}

export function parentPath(path: string): string {
  const trimmed = path.replace(/\/+$/, '');
  if (trimmed === '') return path.startsWith('/') ? '/' : '.';
  const cut = trimmed.lastIndexOf('/');
  if (cut < 0) return '.';
  return cut === 0 ? '/' : trimmed.slice(0, cut);
}

const FILE_NAME_MAX_BYTES = 255;
const utf8 = new TextEncoder();
/** Characters that are not shown or that reorder what is shown: controls (Cc) and format characters (Cf: bidi, zero-width, BOM). */
const UNSEEN = /[\p{Cc}\p{Cf}]/gu;

function cutBytes(text: string, bytes: number): string {
  let kept = '';
  let used = 0;
  for (const point of text) {
    used += utf8.encode(point).byteLength;
    if (used > bytes) break;
    kept += point;
  }
  return kept;
}

/** A device's name made safe to save under: no path separator, unseen character or leading dot, at most 255 bytes. */
export function saveName(name: string): string {
  const last = name.split(/[/\\]/).at(-1) ?? '';
  const clean = last.replaceAll(UNSEEN, '').replace(/^[.\s]+/, '').replace(/[.\s]+$/, '');
  if (clean === '') return 'download';
  if (utf8.encode(clean).byteLength <= FILE_NAME_MAX_BYTES) return clean;
  const extension = /\.[^.]{1,16}$/.exec(clean)?.[0] ?? '';
  const stem = cutBytes(clean.slice(0, clean.length - extension.length), FILE_NAME_MAX_BYTES - utf8.encode(extension).byteLength);
  return `${stem.replace(/[.\s]+$/, '')}${extension}`;
}

/** The marks that change the direction of the text after them: ALM, LRM, RLM, LRE to RLO, and LRI to PDI. */
const BIDI_CONTROLS = /[\u061C\u200E\u200F\u202A-\u202E\u2066-\u2069]/gu;

/**
 * A device's name as the list shows it: with no mark that changes the direction of the text, so that "a\u202Etxt.exe"
 * cannot look like a text file. Each action uses the name as the device gave it.
 */
export function shownName(name: string): string {
  return name.replaceAll(BIDI_CONTROLS, '');
}

export function sortedEntries(entries: readonly FileEntry[]): FileEntry[] {
  const rank = (entry: FileEntry) => (entry.kind === 'dir' ? 0 : 1);
  return entries.toSorted((a, b) => rank(a) - rank(b) || a.name.localeCompare(b.name));
}

const UNITS = ['B', 'KiB', 'MiB', 'GiB', 'TiB'];

export function sizeText(size: number | null): string {
  if (size === null) return '—';
  let value = size;
  let unit = 0;
  while (value >= 1024 && unit < UNITS.length - 1) {
    value /= 1024;
    unit += 1;
  }
  const shown = unit === 0 || value >= 10 ? Math.round(value) : Math.round(value * 10) / 10;
  return `${String(shown)} ${UNITS[unit] ?? 'B'}`;
}

export function timeText(modifiedAt: string | null, locale?: string): string {
  if (modifiedAt === null) return '—';
  const at = new Date(modifiedAt);
  return Number.isNaN(at.getTime()) ? '—' : at.toLocaleString(locale, { dateStyle: 'short', timeStyle: 'short' });
}

/** Linear in the bytes moved (MOT-009). */
export function fraction(done: number, size: number | undefined): number {
  return size === undefined || size === 0 ? 0 : Math.min(1, done / size);
}
