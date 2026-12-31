/**
 * The home of one server, schema 1: the console on the machine and this client make the same shape. It holds codes
 * and numbers; each screen writes the words. A time is whole seconds since 1970.
 */
export const HOME_SCHEMA = 1;

/** The most of each list; `more` counts the rest. */
export const MOST = { apps: 64, drives: 32, needs: 16, jobs: 32 } as const;

/** Why a part could not be read. */
export const UNREAD_REASONS = ['not-asked', 'hub-unreachable', 'machine-away', 'not-allowed', 'not-reported', 'failed'] as const;
export type UnreadReason = (typeof UNREAD_REASONS)[number];

/** The last good value is `stale` and keeps its own time. */
export interface Sampled<T> {
  readonly state: 'known' | 'stale';
  readonly at: number;
  readonly value: T;
}

/** `unsupported` is a part that this version does not have. */
export type Unread = { readonly state: 'unavailable'; readonly reason: UnreadReason } | { readonly state: 'unsupported' };

export type Part<T> = Sampled<T> | Unread;

export const LEVELS = ['ok', 'unknown', 'attention', 'problem'] as const;
export type Level = (typeof LEVELS)[number];

export interface Health {
  readonly level: Level;
  /** The needs that lower the level. */
  readonly reasons: readonly string[];
  /** What the level does not cover. A screen that shows `ok` shows these too. */
  readonly notChecked: readonly string[];
}

export const SEVERITIES = ['problem', 'warning', 'info'] as const;
export type Severity = (typeof SEVERITIES)[number];

export const PAGES = ['home', 'apps', 'drives', 'agents', 'updates', 'jobs', 'settings', 'backups'] as const;
export type Page = (typeof PAGES)[number];

export interface Need {
  readonly id: string;
  readonly severity: Severity;
  readonly page: Page;
  readonly count: number;
}

export interface Needs {
  readonly items: readonly Need[];
  readonly more: number;
  /** False when a part was not read, so an empty list does not mean that nothing needs the person. */
  readonly complete: boolean;
}

export interface Readings {
  readonly cpu: number | null;
  readonly memoryPercent: number | null;
  readonly memoryUsed: number | null;
  readonly memoryTotal: number | null;
  readonly uptime: number | null;
}

export const APP_STATES = ['running', 'unhealthy', 'partly-running', 'failing', 'paused', 'stopped', 'unknown'] as const;
export type AppState = (typeof APP_STATES)[number];

export interface App {
  readonly id: string;
  readonly name: string;
  readonly state: AppState;
}

export interface Apps {
  readonly running: number;
  readonly stopped: number;
  readonly unhealthy: number;
  readonly unknown: number;
  readonly items: readonly App[];
  readonly more: number;
}

export interface Space {
  readonly used: number | null;
  readonly available: number | null;
  readonly total: number | null;
}

export const DISK_HEALTH = ['good', 'watch', 'replace', 'missing', 'unknown'] as const;
export type DiskHealth = (typeof DISK_HEALTH)[number];

export interface Disk {
  readonly name: string;
  readonly kind: string | null;
  readonly bytes: number | null;
  readonly mounted: boolean;
  readonly health: DiskHealth;
  readonly temperature: number | null;
}

export const VOLUME_STATES = ['mounted', 'not-mounted', 'unknown'] as const;
export type VolumeState = (typeof VOLUME_STATES)[number];

export interface Volume {
  readonly name: string;
  readonly state: VolumeState;
  readonly space: Space;
}

export interface Drives {
  readonly system: Space;
  /** Null when the producer cannot tell which data volumes the machine has. */
  readonly volumes: readonly Volume[] | null;
  readonly disks: readonly Disk[];
  readonly more: number;
}

export interface Agents {
  readonly working: number;
  readonly waiting: number;
  readonly complete: boolean;
}

/** Success and cancel are not here: a job that ended so leaves the list. */
export const JOB_STATES = ['queued', 'running', 'waiting', 'failed', 'interrupted'] as const;
export type JobState = (typeof JOB_STATES)[number];

export interface Job {
  readonly id: string;
  readonly kind: string;
  /** Untrusted text, shown as text only (MCP-008). */
  readonly subject: string | null;
  readonly state: JobState;
  readonly step: string | null;
  /** Null when the size of the work is not known: show the step, never a percentage. */
  readonly percent: number | null;
  readonly since: number | null;
}

export const JOB_SCOPES = ['machine', 'hub'] as const;

export interface Jobs {
  readonly active: readonly Job[];
  readonly attention: readonly Job[];
  readonly more: number;
  /** `hub`: only work that the hub started, and the system update. Work started at the machine is missing. */
  readonly scope: (typeof JOB_SCOPES)[number];
  readonly complete: boolean;
}

export const BOOTS = ['current', 'fallback', 'unknown'] as const;

export interface Updates {
  readonly installed: string | null;
  readonly staged: string | null;
  readonly checkedAt: number | null;
  readonly boot: (typeof BOOTS)[number];
}

export const ADMISSIONS = ['open', 'held'] as const;

export interface Work {
  readonly admission: (typeof ADMISSIONS)[number];
}

/** The words of `anima-os-backup status`, worst first; a screen shows the worst of all copies. */
export const BACKUP_STATES = ['not_set_up', 'needs_person', 'failed', 'incomplete', 'late', 'target_away', 'test_failed', 'not_tested', 'running', 'waiting', 'ok'] as const;
export type BackupState = (typeof BACKUP_STATES)[number];

export interface Backups {
  readonly state: BackupState;
  readonly copiedAt: number | null;
  readonly nextAt: number | null;
  /**
   * How many things of the person are not backed up yet, such as apps; null when that is not known. A screen always
   * shows it beside the state. Folders in Removed do not count, and a gap by accident is the state `incomplete`.
   */
  readonly notCovered: number | null;
}

/** The parts that a producer reads; `health` and `needsYou` are worked out from them. */
export interface Parts {
  readonly readings: Part<Readings>;
  readonly apps: Part<Apps>;
  readonly drives: Part<Drives>;
  readonly agents: Part<Agents>;
  readonly jobs: Part<Jobs>;
  readonly updates: Part<Updates>;
  readonly work: Part<Work>;
  readonly backups: Part<Backups>;
}

export interface Home extends Parts {
  readonly schema: typeof HOME_SCHEMA;
  readonly sampledAt: number;
  readonly host: string;
  readonly health: Part<Health>;
  readonly needsYou: Part<Needs>;
}
