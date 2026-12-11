import { describe, expect, it } from 'vitest';
import type { ListedRow } from '$lib/agent-threads/listing/listing';
import type { ThreadSummary } from '../../mobile/api';
import { arranged, type InboxParts, type InboxRow } from '../inbox';
import { isRemote, mixedIn, remoteInProjects, remoteMenu, remoteParts, remoteRow, READ_ONLY_WHY, tagOf } from './remote';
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

describe('TH183: the threads of the other nodes, mixed into the inbox', () => {
  it('puts a thread that needs the person in the active cards, and a working one in Working', () => {
    const parts = remoteParts([summary('a', 'needs_you'), summary('b', 'working'), summary('c', 'starting')], NODES, 'here', none);
    expect(ids(parts.active)).toEqual(['a']);
    expect(ids(parts.working)).toEqual(['b', 'c']);
    expect(parts.active[0]?.status).toBe('approval');
    expect(parts.working[0]?.status).toBe('working');
  });

  it('settles an idle, stopped or unknown thread, as far as the summary says', () => {
    const parts = remoteParts([summary('a', 'idle'), summary('b', 'stopped'), summary('c', 'unknown')], NODES, 'here', none);
    expect(ids(parts.settled).sort()).toEqual(['a', 'b', 'c']);
    expect(parts.settled.every((item) => item.status === null && item.recedes)).toBe(true);
  });

  it('names the node, the project by its repository and the time of the last activity on the row', () => {
    const item = remoteRow(summary('a', 'working', { repository: 'owner/anima-site' }), tagOf('mac', NODES))?.item;
    expect(item?.node).toEqual({ id: 'mac', name: 'MacBook Pro', here: false });
    expect(item?.project).toBe('anima-site');
    expect(item?.since).toEqual(new Date('2026-12-07T14:30:00Z'));
    expect(remoteRow(summary('b', 'idle', { repository: null }), tagOf('mac', NODES))?.item.project).toBe('');
  });

  it('keeps the threads of this computer out of the hub rows, so none shows twice', () => {
    const parts = remoteParts([summary('mine', 'working', { deviceId: 'here' }), summary('runner', 'working'), summary('theirs', 'working')], NODES, 'here', new Set(['runner']));
    expect(ids(parts.working)).toEqual(['theirs']);
  });

  it('shows no thread of the hub while this computer is not known, as they could repeat its own', () => {
    const parts = remoteParts([summary('a', 'working')], NODES, null, none);
    expect(Object.values(parts).flat()).toEqual([]);
  });

  it('leaves out a program or a state that this build does not know', () => {
    expect(remoteRow(summary('a', 'working', { program: 'unknown_agent' }), tagOf('mac', NODES))).toBeNull();
    expect(remoteRow(summary('a', 'exploding'), tagOf('mac', NODES))).toBeNull();
  });

  it('a node that the hub does not list keeps its threads under a plain name', () => {
    expect(tagOf('gone', NODES)).toEqual({ id: 'gone', name: 'Another computer', here: false });
    expect(tagOf(null, NODES)).toEqual({ id: 'hub', name: 'On the hub', here: false });
  });

});

describe('TH183: this computer and the other nodes in one list', () => {
  it('mixes both lists in one order, with the threads that need the person first, and tags this computer', () => {
    const mine = arranged([local('l1')], { now: NOW, seen: new Map([['l1', NOW]]), marks: new Map() });
    const theirs = remoteParts([summary('r1', 'needs_you')], NODES, 'here', none);
    const mixed = mixedIn(mine, theirs, { id: 'here', name: 'framework', here: true });
    expect(ids(mixed.active)).toEqual(['r1', 'l1']);
    expect(mixed.active.map((item) => item.node?.name)).toEqual(['MacBook Pro', 'framework']);
    expect(mixed.active.map(isRemote)).toEqual([true, false]);
  });

  it('leaves the rows of this computer as they are while the page does not know it', () => {
    const mine = arranged([local('l1')], { now: NOW, seen: new Map(), marks: new Map() });
    const mixed = mixedIn(mine, remoteParts([], NODES, null, none), null);
    expect(mixed.active[0]?.node).toBeUndefined();
    expect(isRemote(mixed.active[0] as InboxRow)).toBe(false);
  });

  it('the project filter keeps a remote thread whose project has the name of a chosen folder', () => {
    const parts: InboxParts = remoteParts([summary('a', 'working', { repository: 'anima-site' }), summary('b', 'working', { repository: 'other' })], NODES, 'here', none);
    expect(ids(remoteInProjects(parts, new Set(['/w/anima-site'])).working)).toEqual(['a']);
    expect(ids(remoteInProjects(parts, new Set()).working)).toEqual(['a', 'b']);
  });

  it('the menu of a remote thread copies its ID and says why the rest is off', () => {
    const entries = remoteMenu();
    expect(entries).toContainEqual(expect.objectContaining({ kind: 'choice', id: 'copy-id' }));
    expect(entries).toContainEqual({ kind: 'group', label: READ_ONLY_WHY, reason: true });
    expect(entries.some((entry) => entry.kind === 'choice' && entry.id === 'settle')).toBe(false);
  });
});
