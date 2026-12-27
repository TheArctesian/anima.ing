import { describe, expect, it } from 'vitest';
import type { ListedRow } from '$lib/agent-threads/listing/listing';
import type { ThreadSummary } from '../../mobile/api';
import type { Seen } from '$lib/agent-threads/state';
import { arranged, type InboxParts, type InboxRow } from '../inbox';
import { isRemote, marksOffWhy, mixedIn, remoteInProjects, readOnlyWhy, remoteMenu, remoteParts, READ_ONLY_WHY, selectionMenu, tagOf } from './remote';
import type { ListedNode } from './tag';

const NOW = new Date('2026-12-07T15:00:00Z');
const MAC: ListedNode = { id: 'mac', name: 'MacBook Pro', os: 'MACOS', distribution: null, status: 'UP', here: false };
const HERE: ListedNode = { id: 'here', name: 'framework', os: 'LINUX', distribution: null, status: 'UP', here: true };
const NODES = [HERE, MAC];

function summary(id: string, state: string, more: Partial<ThreadSummary> = {}): ThreadSummary {
  return { id, deviceId: 'mac', program: 'codex', state, title: id, activityAt: '2026-12-07T14:30:00Z', repository: 'anima-site', ...more } as ThreadSummary;
}

function local(id: string): ListedRow {
  return { id, program: 'claude_code', title: id, folder: '/w/anima.ing', branch: null, model: null, started: null, last: new Date(NOW.getTime() - 60_000), tail: 'turn_ended', pinned: false, archived: false };
}

const ids = (rows: readonly InboxRow[]): string[] => rows.map((item) => item.row.id);
const none = new Set<string>();

function parted(summaries: readonly ThreadSummary[], here: string | null = 'here', localIds: ReadonlySet<string> = none, seen: Seen = new Map()): InboxParts {
  return remoteParts({ summaries, nodes: NODES, here, localIds }, { now: NOW, seen });
}

const KEPT = { settledAt: null, unsettledAt: null, snoozedAt: null, snoozedUntil: null, wokeAt: null };
const HOUR = 3_600_000;
const before = (hours: number): string => new Date(NOW.getTime() - hours * HOUR).toISOString();

describe('TH183: the threads of the other nodes, mixed into the inbox', () => {
  it('puts a thread that needs the person in the active cards, and a working one in Working', () => {
    const parts = parted([summary('a', 'needs_you'), summary('b', 'working'), summary('c', 'starting')], 'here', none);
    expect(ids(parts.active)).toEqual(['a']);
    expect(ids(parts.working)).toEqual(['b', 'c']);
    expect(parts.active[0]?.status).toBe('approval');
    expect(parts.working[0]?.status).toBe('working');
  });

  it('keeps a turn that ended in the active cards as Done, as on the computer that runs it', () => {
    const idle = parted([summary('a', 'idle')]).active[0];
    const own = arranged([{ ...local('a'), last: new Date('2026-12-07T14:30:00Z') }], { now: NOW, seen: new Map(), marks: new Map() }).active[0];
    expect(idle?.status).toBe('done');
    expect(idle?.status).toBe(own?.status);
    expect(parted([summary('a', 'idle')], 'here', none, new Map([['a', NOW]])).active[0]?.status).toBeNull();
  });

  it('takes the shelf from the marks and the newest prompt that the hub keeps', () => {
    const parts = parted([
      summary('settled', 'idle', { promptedAt: before(2), marks: { ...KEPT, settledAt: before(0.1) } }),
      summary('prompted', 'idle', { promptedAt: before(0.05), marks: { ...KEPT, settledAt: before(0.1) } }),
      summary('snoozed', 'idle', { promptedAt: before(2), marks: { ...KEPT, snoozedAt: before(0.1), snoozedUntil: before(-3) } }),
      summary('quiet', 'idle', { activityAt: before(24 * 9), promptedAt: before(24 * 9), marks: KEPT }),
    ]);
    expect(ids(parts.settled).sort()).toEqual(['quiet', 'settled']);
    expect(ids(parts.snoozed)).toEqual(['snoozed']);
    expect(ids(parts.active)).toEqual(['prompted']);
  });

  it('names the node, the project by its repository and the time of the last activity on the row', () => {
    const item = parted([summary('a', 'working', { repository: 'owner/anima-site' })]).working[0];
    expect(item?.node).toEqual({ id: 'mac', name: 'MacBook Pro', here: false });
    expect(item?.project).toBe('anima-site');
    expect(item?.since).toEqual(new Date('2026-12-07T14:30:00Z'));
    expect(parted([summary('b', 'working', { repository: null })]).working[0]?.project).toBe('');
  });

  it('keeps the threads of this computer out of the hub rows, so none shows twice', () => {
    const parts = parted([summary('mine', 'working', { deviceId: 'here' }), summary('runner', 'working'), summary('theirs', 'working')], 'here', new Set(['runner']));
    expect(ids(parts.working)).toEqual(['theirs']);
  });

  it('shows no thread of the hub while this computer is not known, as they could repeat its own', () => {
    const parts = parted([summary('a', 'working')], null, none);
    expect(Object.values(parts).flat()).toEqual([]);
  });

  it('leaves out a program or a state that this build does not know', () => {
    expect(Object.values(parted([summary('a', 'working', { program: 'unknown_agent' }), summary('b', 'exploding')])).flat()).toEqual([]);
  });

  it('a node that the hub does not list keeps its threads under a plain name', () => {
    expect(tagOf('gone', NODES)).toEqual({ id: 'gone', name: 'Another computer', here: false });
    expect(tagOf(null, NODES)).toEqual({ id: 'hub', name: 'On the hub', here: false });
  });

});

describe('TH183: this computer and the other nodes in one list', () => {
  it('mixes both lists in one order, with the threads that need the person first, and tags this computer', () => {
    const mine = arranged([local('l1')], { now: NOW, seen: new Map([['l1', NOW]]), marks: new Map() });
    const theirs = parted([summary('r1', 'needs_you')], 'here', none);
    const mixed = mixedIn(mine, theirs, { id: 'here', name: 'framework', here: true });
    expect(ids(mixed.active)).toEqual(['r1', 'l1']);
    expect(mixed.active.map((item) => item.node?.name)).toEqual(['MacBook Pro', 'framework']);
    expect(mixed.active.map(isRemote)).toEqual([true, false]);
  });

  it('leaves the rows of this computer as they are while the page does not know it', () => {
    const mine = arranged([local('l1')], { now: NOW, seen: new Map(), marks: new Map() });
    const mixed = mixedIn(mine, parted([], null, none), null);
    expect(mixed.active[0]?.node).toBeUndefined();
    expect(isRemote(mixed.active[0] as InboxRow)).toBe(false);
  });

  it('the project filter keeps a remote thread whose project has the name of a chosen folder', () => {
    const parts: InboxParts = parted([summary('a', 'working', { repository: 'anima-site' }), summary('b', 'working', { repository: 'other' })], 'here', none);
    expect(ids(remoteInProjects(parts, new Set(['/w/anima-site'])).working)).toEqual(['a']);
    expect(ids(remoteInProjects(parts, new Set()).working)).toEqual(['a', 'b']);
  });

  const row = (marks?: ThreadSummary['marks']): InboxRow => parted([summary('a', 'idle', marks === undefined ? {} : { marks, promptedAt: before(1) })]).active[0] as InboxRow;
  const choices = (entries: ReturnType<typeof remoteMenu>): string[] => entries.flatMap((entry) => (entry.kind === 'choice' ? [entry.id] : []));

  it('the menu of a remote thread settles and snoozes it, copies its ID and says why the rest is off', () => {
    const entries = remoteMenu(row(KEPT), { settled: false, snoozed: false }, []);
    expect(choices(entries)).toEqual(['settle', 'snooze', 'copy-id']);
    expect(choices(remoteMenu(row(KEPT), { settled: true, snoozed: false }, []))).toContain('unsettle');
    expect(choices(remoteMenu(row(KEPT), { settled: false, snoozed: true }, []))).toContain('wake');
    expect(entries).toContainEqual({ kind: 'group', label: READ_ONLY_WHY, reason: true });
    expect(readOnlyWhy([row(KEPT)], 'mark')).toBeNull();
    expect(readOnlyWhy([row(KEPT)], 'remove')).toBe(READ_ONLY_WHY);
  });

  it('shows settle and snooze off, with the reason, when the hub is older than the marks', () => {
    const entries = remoteMenu(row(), { settled: false, snoozed: false }, []);
    expect(choices(entries)).toEqual(['settle', 'snooze', 'copy-id']);
    expect(entries.filter((entry) => entry.kind === 'choice' && entry.disabled === true)).toHaveLength(2);
    const why = marksOffWhy(row(), null);
    expect(why).toMatch(/^Update the hub/);
    expect(entries).toContainEqual({ kind: 'group', label: why, reason: true });
    expect(readOnlyWhy([row()], 'mark')).toBe(why);
    expect(readOnlyWhy([row()], 'copy')).toBeNull();
  });

  it('the runner of this computer turns off settling for its own threads only', () => {
    const mine = arranged([local('l1')], { now: NOW, seen: new Map(), marks: new Map() }).active[0] as InboxRow;
    expect(marksOffWhy(mine, 'The runner is off.')).toBe('The runner is off.');
    expect(marksOffWhy(row(KEPT), 'The runner is off.')).toBeNull();
  });

  it('a selection with a remote thread can still settle, and nothing else', () => {
    const mine = arranged([local('l1')], { now: NOW, seen: new Map(), marks: new Map() }).active[0] as InboxRow;
    const entries = selectionMenu([mine, row(KEPT)], { listing: true, marks: true, why: '' }, []);
    const on = entries.flatMap((entry) => (entry.kind === 'choice' && entry.disabled !== true ? [entry.id] : []));
    expect(on.some((id) => id.startsWith('settle'))).toBe(true);
    expect(on.some((id) => /remove|archive|pin/u.test(id))).toBe(false);
  });
});
