import { DEGRADED_ABOVE } from '$lib/metrics/units';
import { MOST, SEVERITIES, type BackupState, type Need, type Needs, type Page, type Part, type Parts, type Severity } from './home';
import { valueOf } from './part';

/** Whether the machine answers the hub: `restarting` has a notice of its return (AOS-046). */
export type Presence = 'here' | 'restarting' | 'quiet' | 'down' | 'unknown';

interface Kind {
  readonly id: string;
  readonly severity: Severity;
  readonly page: Page;
}

/** The order inside one severity; an id that is not here comes after, by name. */
const KINDS = [
  { id: 'machine-down', severity: 'problem', page: 'home' },
  { id: 'drive-replace', severity: 'problem', page: 'drives' },
  { id: 'app-trouble', severity: 'problem', page: 'apps' },
  { id: 'machine-quiet', severity: 'warning', page: 'home' },
  { id: 'drive-watch', severity: 'warning', page: 'drives' },
  { id: 'volume-not-mounted', severity: 'warning', page: 'drives' },
  { id: 'space-low', severity: 'warning', page: 'drives' },
  { id: 'update-returned', severity: 'warning', page: 'updates' },
  { id: 'backup-needs-person', severity: 'warning', page: 'backups' },
  { id: 'backup-failed', severity: 'warning', page: 'backups' },
  { id: 'backup-incomplete', severity: 'warning', page: 'backups' },
  { id: 'backup-late', severity: 'warning', page: 'backups' },
  /** The last test restore failed. */
  { id: 'backup-test-failed', severity: 'warning', page: 'backups' },
  { id: 'job-attention', severity: 'warning', page: 'jobs' },
  { id: 'work-held', severity: 'warning', page: 'agents' },
  { id: 'agent-waiting', severity: 'info', page: 'agents' },
  { id: 'update-ready', severity: 'info', page: 'updates' },
  { id: 'machine-restarting', severity: 'info', page: 'home' },
] as const satisfies readonly Kind[];

type KnownNeed = (typeof KINDS)[number]['id'];

/** The backups have one state, so at most one of their needs applies. */
const BACKUP_NEEDS: Readonly<Partial<Record<BackupState, KnownNeed>>> = {
  needs_person: 'backup-needs-person', failed: 'backup-failed', incomplete: 'backup-incomplete', late: 'backup-late', test_failed: 'backup-test-failed',
};

const COMPLETE: readonly (keyof Parts)[] = ['readings', 'apps', 'drives', 'agents', 'jobs', 'updates'];

export interface HubFacts {
  readonly presence: Presence;
  /** The hub gives the machine no work after failures; null when that was not read (K10 Section 11). */
  readonly workHeld: boolean | null;
}

export function needsYou(parts: Parts, facts: HubFacts, now: number): Part<Needs> {
  const counts = found(parts, facts);
  const items = KINDS.flatMap((kind) => (counts[kind.id] > 0 ? [{ ...kind, count: counts[kind.id] }] : []));
  const complete = facts.workHeld !== null && facts.presence !== 'unknown'
    && COMPLETE.every((name) => parts[name].state === 'known')
    && (parts.backups.state === 'known' || parts.backups.state === 'unsupported')
    && valueOf(parts.agents)?.complete === true && valueOf(parts.jobs)?.complete === true;
  return { state: 'known', at: now, value: { ...ordered(items), complete } };
}

function found(parts: Parts, facts: HubFacts): Readonly<Record<KnownNeed, number>> {
  const drives = valueOf(parts.drives);
  const updates = valueOf(parts.updates);
  const backups = valueOf(parts.backups);
  const backup = backups === null ? undefined : BACKUP_NEEDS[backups.state];
  const disks = (health: string): number => drives?.disks.filter((disk) => disk.health === health).length ?? 0;
  return {
    'machine-down': Number(facts.presence === 'down'),
    'machine-quiet': Number(facts.presence === 'quiet'),
    'machine-restarting': Number(facts.presence === 'restarting'),
    'drive-replace': disks('replace') + disks('missing'),
    'drive-watch': disks('watch'),
    'volume-not-mounted': drives?.volumes?.filter((volume) => volume.state === 'not-mounted').length ?? 0,
    'space-low': Number(spaceLow(drives?.system)),
    'app-trouble': valueOf(parts.apps)?.unhealthy ?? 0,
    'update-returned': Number(updates?.boot === 'fallback'),
    'update-ready': Number(updates?.staged != null),
    'backup-needs-person': Number(backup === 'backup-needs-person'),
    'backup-failed': Number(backup === 'backup-failed'),
    'backup-incomplete': Number(backup === 'backup-incomplete'),
    'backup-late': Number(backup === 'backup-late'),
    'backup-test-failed': Number(backup === 'backup-test-failed'),
    'job-attention': jobsLeft(parts, backup !== undefined),
    'agent-waiting': valueOf(parts.agents)?.waiting ?? 0,
    'work-held': Number(facts.workHeld === true),
  };
}

/** The jobs that a need of the backups already names. A restore is the person's own request, so it always stays. */
const BACKUP_JOBS: readonly string[] = ['backup', 'backup-test', 'backup-cleanup'];

function jobsLeft(parts: Parts, backupNamed: boolean): number {
  const attention = valueOf(parts.jobs)?.attention ?? [];
  return attention.filter((job) => !(backupNamed && BACKUP_JOBS.includes(job.kind))).length;
}

function spaceLow(space: { readonly used: number | null; readonly total: number | null } | undefined): boolean {
  return space?.used != null && space.total !== null && space.total > 0 && (space.used / space.total) * 100 > DEGRADED_ABOVE;
}

/** One row for one id, the worst severity and the largest count of it, in one order for both producers. */
export function ordered(items: readonly Need[]): Pick<Needs, 'items' | 'more'> {
  const rows = new Map<string, Need>();
  for (const need of items) {
    const other = rows.get(need.id);
    const worst = other === undefined || rank(need) < rank(other) ? need : other;
    rows.set(need.id, { ...worst, count: Math.max(need.count, other?.count ?? 0) });
  }
  const sorted = [...rows.values()].sort((a, b) => rank(a) - rank(b) || place(a) - place(b) || a.id.localeCompare(b.id));
  return { items: sorted.slice(0, MOST.needs), more: Math.max(0, sorted.length - MOST.needs) };
}

function rank(need: Need): number {
  return SEVERITIES.indexOf(need.severity);
}

function place(need: Need): number {
  const at = KINDS.findIndex((kind) => kind.id === need.id);
  return at === -1 ? KINDS.length : at;
}
