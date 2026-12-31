import { health, worse } from '../health';
import {
  ADMISSIONS, APP_STATES, BACKUP_STATES, BOOTS, DISK_HEALTH, HOME_SCHEMA, JOB_SCOPES, JOB_STATES, LEVELS, MOST, PAGES, SEVERITIES, UNREAD_REASONS, VOLUME_STATES,
  type Agents, type App, type Apps, type Backups, type Disk, type Drives, type Health, type Home, type Job, type Jobs, type Need, type Needs, type Part,
  type Parts, type Readings, type Space, type Updates, type Volume, type Work,
} from '../home';
import { ordered } from '../needs-you';
import { sampled, valueOf } from '../part';
import { amount, code, degrees, fields, flag, listOf, oneOf, orNull, percent, Refused, shape, text, whole, type Reader } from './fields';

/** The most of one answer of the console. */
export const MOST_BYTES = 64 * 1024;

export type ParsedHome =
  | { readonly ok: true; readonly home: Home }
  | { readonly ok: false; readonly reason: 'too-large' | 'not-json' | 'schema-unknown' }
  | { readonly ok: false; readonly reason: 'shape'; readonly path: string };

const partState = oneOf(['known', 'stale', 'unavailable', 'unsupported']);

function part<T>(read: Reader<T>): Reader<Part<T>> {
  return (value, path) => {
    const found = fields(value, path);
    const state = partState(found['state'], `${path}.state`);
    if (state === 'unsupported') return { state };
    if (state === 'unavailable') return { state, reason: oneOf(UNREAD_REASONS)(found['reason'], `${path}.reason`) };
    return { state, at: whole(found['at'], `${path}.at`), value: read(found['value'], `${path}.value`) };
  };
}

const readings = shape<Readings>({ cpu: orNull(percent), memoryPercent: orNull(percent), memoryUsed: orNull(amount), memoryTotal: orNull(amount), uptime: orNull(amount) });
const app = shape<App>({ id: text, name: text, state: oneOf(APP_STATES) });
const apps = shape<Apps>({ running: whole, stopped: whole, unhealthy: whole, unknown: whole, items: listOf(app, MOST.apps), more: whole });
const space = shape<Space>({ used: orNull(amount), available: orNull(amount), total: orNull(amount) });
const disk = shape<Disk>({ name: text, kind: orNull(code), bytes: orNull(amount), mounted: flag, health: oneOf(DISK_HEALTH), temperature: orNull(degrees) });
const volume = shape<Volume>({ name: text, state: oneOf(VOLUME_STATES), space });
const drives = shape<Drives>({ system: space, volumes: orNull(listOf(volume, MOST.drives)), disks: listOf(disk, MOST.drives), more: whole });
const agents = shape<Agents>({ working: whole, waiting: whole, complete: flag });
const job = shape<Job>({ id: text, kind: code, subject: orNull(text), state: oneOf(JOB_STATES), step: orNull(code), percent: orNull(percent), since: orNull(whole) });
const jobs = shape<Jobs>({ active: listOf(job, MOST.jobs), attention: listOf(job, MOST.jobs), more: whole, scope: oneOf(JOB_SCOPES), complete: flag });
const updates = shape<Updates>({ installed: orNull(text), staged: orNull(text), checkedAt: orNull(whole), boot: oneOf(BOOTS) });
const work = shape<Work>({ admission: oneOf(ADMISSIONS) });
const need = shape<Need>({ id: code, severity: oneOf(SEVERITIES), page: oneOf(PAGES), count: whole });
const needs = shape<Needs>({ items: listOf(need, MOST.needs), more: whole, complete: flag });
const judged = shape<Health>({ level: oneOf(LEVELS), reasons: listOf(code, MOST.needs), notChecked: listOf(code, MOST.needs) });

const backupsValue = shape<Backups>({ state: oneOf(BACKUP_STATES), copiedAt: orNull(whole), nextAt: orNull(whole), notCovered: orNull(whole) });

/** A newer backup program can have a word that this client does not know: then only this part is not known. */
const backups: Reader<Part<Backups>> = (value, path) => {
  const found = part(fields)(value, path);
  if (!sampled(found)) return found;
  const word = code(found.value['state'], `${path}.value.state`);
  const known = BACKUP_STATES.some((state) => state === word);
  return known ? { ...found, value: backupsValue(found.value, `${path}.value`) } : { state: 'unavailable', reason: 'failed' };
};

const parts = shape<Parts>({
  readings: part(readings), apps: part(apps), drives: part(drives), agents: part(agents), jobs: part(jobs), updates: part(updates), work: part(work), backups,
});

/** The `home` answer of the console, as the whole text that it sent. */
export function parseHome(source: string): ParsedHome {
  if (new TextEncoder().encode(source).length > MOST_BYTES) return { ok: false, reason: 'too-large' };
  let sent: unknown;
  try {
    sent = JSON.parse(source);
  } catch {
    return { ok: false, reason: 'not-json' };
  }
  try {
    const found = fields(sent, 'home');
    if (found['schema'] !== HOME_SCHEMA) return { ok: false, reason: 'schema-unknown' };
    return { ok: true, home: homeFrom(found) };
  } catch (error) {
    if (error instanceof Refused) return { ok: false, reason: 'shape', path: error.path };
    throw error;
  }
}

function homeFrom(found: Readonly<Record<string, unknown>>): Home {
  const read = parts(found, 'home');
  const sampledAt = whole(found['sampledAt'], 'home.sampledAt');
  const asked = part(needs)(found['needsYou'], 'home.needsYou');
  const needsYou = sampled(asked) ? { ...asked, value: inOrder(asked.value) } : asked;
  const sent = part(judged)(found['health'], 'home.health');
  return { schema: HOME_SCHEMA, sampledAt, host: text(found['host'], 'home.host'), health: judge(sent, read, needsYou, sampledAt), needsYou, ...read };
}

function inOrder(sent: Needs): Needs {
  const { items, more } = ordered(sent.items);
  return { ...sent, items, more: sent.more + more };
}

/** The level that the parts give, unless the console found a worse one: a sent `ok` never hides a part that was not read. */
function judge(sent: Part<Health>, read: Parts, needsYou: Part<Needs>, at: number): Part<Health> {
  const own = health(read, needsYou, at);
  const mine = valueOf(own);
  const theirs = valueOf(sent);
  if (mine === null || theirs === null) return own;
  return { state: 'known', at, value: {
    level: worse(mine.level, theirs.level),
    reasons: [...new Set([...mine.reasons, ...theirs.reasons])],
    notChecked: [...new Set([...mine.notChecked, ...theirs.notChecked])],
  } };
}
