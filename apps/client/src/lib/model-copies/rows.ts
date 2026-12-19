import type { Tone } from '$lib/containers/rows';
import { byGreatest, matches, type Choice, type Pill } from '$lib/hosting/toolbar/toolbar';
import { formatBytes, formatBytesPerSecond, formatSpeed } from '$lib/metrics/units';
import type { CopyLoad, CopyState, ModelCopy, PullMachine } from './api';
import { keptBy } from './found';

/** One row of the section Models: one copy of a variant on its machine (HSE-013). */
export interface CopyRow {
  readonly id: string;
  readonly address: string;
  /** "GGUF · Q4_K_M · 1 file · 4.7 GiB". */
  readonly what: string;
  readonly state: string;
  readonly tone: Tone;
  /** "40 % · 1.9 GiB of 4.7 GiB · 12.0 MiB/s · 4 min left" while a pull runs; empty in each other state. */
  readonly progress: string;
  /** The share of the pull that is done, 0 to 100; null when no pull runs. */
  readonly percent: number | null;
  /** Why the copy failed, or why its removal failed, in words; empty when nothing failed. */
  readonly reason: string;
  /** A removal is asked for already: the row offers no second one. */
  readonly removing: boolean;
  /** "In memory · pinned" while a server of the machine holds the copy (FIT-022, FIT-023); empty when none does. */
  readonly load: string;

}

/** The copies of one machine (HSE-013 as HSE-002): its header, then its rows. */
export interface MachineGroup {
  readonly id: string;
  readonly name: string;
  /** "2 models · 9.4 GiB". */
  readonly summary: string;
  readonly rows: readonly CopyRow[];
}

const STATES: Readonly<Record<CopyState, { readonly word: string; readonly tone: Tone }>> = {
  QUEUED: { word: 'Waiting', tone: 'unknown' },
  DOWNLOADING: { word: 'Downloading', tone: 'warning' },
  DOWNLOADED: { word: 'Downloaded', tone: 'up' },
  VALIDATING: { word: 'Validating runtime', tone: 'warning' },
  VALIDATED: { word: 'Runtime validated', tone: 'up' },
  FAILED: { word: 'Failed', tone: 'down' },
  REMOVING: { word: 'Removing', tone: 'unknown' },
};

/** The states in which the hub changes the copy without the operator: the section reads again while one is shown. */
const MOVING: ReadonlySet<CopyState> = new Set(['QUEUED', 'DOWNLOADING', 'VALIDATING', 'REMOVING']);

/** The words of the causes that a pull or a removal can end with (K11 Section 5); a code not here is shown as it is. */
const REASONS: Readonly<Record<string, string>> = {
  checksum: 'A file did not match its SHA-256 value.',
  size: 'A file did not have its size.',
  source_failed: 'The source did not answer.',
  fetch_failed: 'The download process stopped.',
  disk_share: 'The machine has no room for it in its disk share.',
  limit_disk: 'The download went over its disk limit.',
  source_not_permitted: 'The machine does not take files from this source.',
  file_rejected: 'The machine refused a file of it.',
  file_type: 'The machine refused the type of a file.',
  copy_unknown: 'The machine does not have this copy.',
  actor_not_permitted: 'The machine does not take this work from who asked.',
  isolation_failed: 'The machine could not isolate the download.',
  copy_changed: 'A file of the found model changed where it is.',
  copy_missing: 'A file of the found model is gone, or the machine no longer reads its folder.',
  found_unknown: 'The machine no longer finds the model.',
  probe_failed: 'The runtime did not pass the fixed request.',
  runtime_changed: 'The runtime changed after validation.',
  runtime_not_configured: 'No approved runtime matches this machine. Check the runtime sources.',
  runtime_not_installed: 'Install a compatible runtime on this machine.',
  runtime_advisory: 'An advisory blocks this runtime. Update it before loading the model.',
  runtime_not_signed: 'Select a runtime approved by the signed release list.',
  runtime_too_old: 'Update the runtime to a supported release.',
  memory_busy: 'Memory is in use. Wait for another model to finish.',
  memory_share: 'The model exceeds the memory budget. Try a smaller variant or a shorter context.',
  unsupported_model: 'This runtime cannot load the selected model. Choose a compatible variant.',
  start_failed: 'The runtime could not start. Check the driver and runtime installation.',
  unknown: 'The work ended with no reason.',
};

export function stateWord(state: CopyState): string {
  return STATES[state].word;
}

export function reasonWords(reason: string | null): string {
  if (reason === null) return '';
  return REASONS[reason] ?? reason;
}

/** Whether a copy changes on its own: the section reads the hub again while one does (PULL-007). */
export function isMoving(copies: readonly ModelCopy[]): boolean {
  return copies.some((copy) => MOVING.has(copy.state));
}

function progressOf(copy: ModelCopy): Pick<CopyRow, 'progress' | 'percent'> {
  const progress = copy.progress;
  if (progress === null || progress.totalBytes <= 0) return { progress: '', percent: null };
  const percent = Math.min(100, Math.floor((progress.bytes / progress.totalBytes) * 100));
  const parts = [`${String(percent)} %`, `${formatBytes(progress.bytes)} of ${formatBytes(progress.totalBytes)}`];
  if (progress.bytesPerSecond > 0) parts.push(formatBytesPerSecond(progress.bytesPerSecond));
  if (progress.secondsLeft !== null) parts.push(timeLeft(progress.secondsLeft));
  return { progress: parts.join(' · '), percent };
}

function timeLeft(seconds: number): string {
  if (seconds < 60) return 'less than a minute left';
  const minutes = Math.round(seconds / 60);
  if (minutes < 120) return `${String(minutes)} min left`;
  return `${String(Math.round(minutes / 60))} h left`;
}

const plural = (n: number, word: string) => `${String(n)} ${word}${n === 1 ? '' : 's'}`;

/** "GGUF · Q4_K_M · 1 file · 4.7 GiB"; a found copy says where it is instead of its quantisation (PULL-012). */
function whatOf(copy: ModelCopy): string {
  const second = copy.origin === 'FOUND' ? keptBy(copy.repository) : copy.quantisation;
  return [copy.format, second, plural(copy.fileCount, 'file'), formatBytes(copy.sizeBytes)].filter((part) => part !== '').join(' · ');
}

const LOADS: Readonly<Record<CopyLoad['state'], string>> = {
  LOADING: 'Loading into memory',
  READY: 'In memory',
  ACTIVE: 'In memory, answering',
  UNLOADING: 'Unloading from memory',
};

function idleWords(seconds: number): string {
  if (seconds < 120) return `${String(seconds)} s`;
  if (seconds < 7200) return `${String(Math.round(seconds / 60))} min`;
  return `${String(Math.round(seconds / 3600))} h`;
}

export function loadStateWord(load: CopyLoad): string {
  return LOADS[load.state];
}

/** The last reported load of a copy, independently of any requested memory policy. */
export function loadWords(load: CopyLoad | null): string {
  if (load === null) return '';
  return `Last reported ${loadStateWord(load).toLowerCase()} · ${load.pinned ? 'pinned' : `${idleWords(load.idleSeconds)} idle timeout`}`;
}

export function canKeep(copy: ModelCopy): boolean {
  return copy.state === 'DOWNLOADED' || copy.state === 'VALIDATED';
}

function row(copy: ModelCopy): CopyRow {
  const { word, tone } = STATES[copy.state];
  return {
    id: copy.id,
    address: copy.address,
    what: [whatOf(copy), copy.pool ? `Experimental pool with ${copy.pool.worker}` : formatSpeed(copy.speed)].filter(Boolean).join(' · '),
    state: word,
    tone,
    ...progressOf(copy),
    reason: reasonWords(copy.reason),
    removing: copy.state === 'REMOVING',
    load: loadWords(copy.load),
  };
}

/**
 * HSE-013: the copies in one group for each machine, the machines by name, the copies by address; `machine` narrows to
 * one.
 */
export function machineGroups(copies: readonly ModelCopy[], machine: string, sort: CopySort = 'name'): readonly MachineGroup[] {
  const byPlace = new Map<string, { name: string; copies: ModelCopy[] }>();
  for (const copy of copies) {
    if (machine !== '' && copy.place.id !== machine) continue;
    const group = byPlace.get(copy.place.id) ?? { name: copy.place.name, copies: [] };
    group.copies.push(copy);
    byPlace.set(copy.place.id, group);
  }
  return [...byPlace]
    .map(([id, group]) => {
      const sorted = sort === 'size' ? byGreatest(group.copies, (copy) => copy.sizeBytes, (copy) => copy.address) : group.copies.toSorted((a, b) => a.address.localeCompare(b.address));
      const bytes = sorted.reduce((sum, copy) => sum + copy.sizeBytes, 0);
      return { id, name: group.name, summary: `${plural(sorted.length, 'model')} · ${formatBytes(bytes)}`, rows: sorted.map(row) };
    })
    .sort((a, b) => a.name.localeCompare(b.name));
}

export const MODEL_WORK_STOPS: Readonly<Record<NonNullable<PullMachine['stop']>, string>> = {
  NO_SWITCH: 'never asked this hub for work',
  SWITCH_OFF: 'its switch "takes work" is off',
  OFF_IN_HUB: 'off in the hub',
  QUIET_HOURS: 'in its quiet hours',
  ON_BATTERY: 'on battery',
  OPERATOR_ACTIVE: 'in use',
};

/** HSE-021: all copies, or the copies that failed. */
export type CopyShow = 'all' | 'loaded' | 'needs-you';

export function reportedLoaded(copy: ModelCopy): boolean {
  return copy.load?.state === 'READY' || copy.load?.state === 'ACTIVE';
}

export type CopySort = 'name' | 'size';

export const COPY_SORTS: readonly Choice<CopySort>[] = [
  { value: 'name', label: 'Name' },
  { value: 'size', label: 'Size' },
];

export function copyPills(copies: readonly ModelCopy[]): readonly Pill<CopyShow>[] {
  return [
    { value: 'all', label: 'All', count: copies.length },
    { value: 'loaded', label: 'In memory', count: copies.filter(reportedLoaded).length },
    { value: 'needs-you', label: 'Needs you', count: copies.filter((copy) => copy.state === 'FAILED').length },
  ];
}

/** The copies that the search of their name and the pill keep. */
export function shownCopies(copies: readonly ModelCopy[], search: string, show: CopyShow): readonly ModelCopy[] {
  return copies.filter((copy) => (show === 'all' || (show === 'loaded' ? reportedLoaded(copy) : copy.state === 'FAILED')) && matches(search, copy.address));
}

/** The name of a machine in the choice of a pull, with why it takes no model work now. */
export function machineChoice(machine: PullMachine): string {
  return machine.stop === null ? machine.name : `${machine.name} (${MODEL_WORK_STOPS[machine.stop]})`;
}
