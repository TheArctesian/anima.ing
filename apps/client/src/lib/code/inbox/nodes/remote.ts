/**
 * The threads of the other nodes in the Code inbox (TH183, ruling "Mixed in + grouping"). Pure: the summaries of the hub,
 * the nodes and this computer go in; rows with the same parts as the local ones come out. A remote thread is read only
 * here until a handoff exists, so what settles, snoozes or renames a thread is off for it, with a reason.
 */
import type { MenuEntry } from '../../kit/menu';
import type { ThreadState } from '$lib/agent-threads/state';
import { needsYou } from '$lib/agent-threads/state';
import { folderName, type Program, type Tail } from '$lib/agent-threads/thread';
import type { ThreadSummary } from '../../mobile/api';
import { sortParts, statusOf, type InboxParts, type InboxRow } from '../inbox';
import { ON_HUB } from '../../mobile/place';
import type { ListedNode, NodeTag } from './tag';

/** The tag of a thread on the hub, which has no node (R-NEW-botruns). */
const HUB_TAG = 'hub';

/** Why the marks of the runner are off on a thread of another node. */
export const READ_ONLY_WHY = 'A thread of another node is read only here until a handoff exists.';

const PROGRAMS: ReadonlySet<string> = new Set<Program>(['claude_code', 'codex', 'grok']);

type RemotePart = 'active' | 'working' | 'settled';

/** What the summary of the hub says of a thread, in the words of the inbox; it does not say if the person has seen it. */
const STATES: Readonly<Record<string, { readonly state: ThreadState; readonly tail: Tail; readonly part: RemotePart }>> = {
  needs_you: { state: 'asks', tail: 'asks', part: 'active' },
  starting: { state: 'starting', tail: 'starting', part: 'working' },
  working: { state: 'working', tail: 'running', part: 'working' },
  idle: { state: 'idle', tail: 'turn_ended', part: 'settled' },
  stopped: { state: 'stopped', tail: 'stopped', part: 'settled' },
  unknown: { state: 'idle', tail: 'nothing', part: 'settled' },
};

/** The node a thread of the hub belongs to; a node the hub does not list yet keeps its ID and a plain name. */
export function tagOf(deviceId: string | null, nodes: readonly ListedNode[]): NodeTag {
  if (deviceId === null) return { id: HUB_TAG, name: ON_HUB, here: false };
  const known = nodes.find((node) => node.id === deviceId);
  return known === undefined ? { id: deviceId, name: 'Another computer', here: false } : { id: known.id, name: known.name, here: known.here };
}

/** A row of one summary, and the part it belongs in; `null` for a program or a state that this build does not know. */
export function remoteRow(summary: ThreadSummary, node: NodeTag): { readonly item: InboxRow; readonly part: RemotePart } | null {
  const reading = STATES[summary.state];
  if (reading === undefined || !PROGRAMS.has(summary.program)) return null;
  const last = new Date(summary.activityAt);
  const row = {
    id: summary.id,
    program: summary.program as Program,
    title: summary.title,
    folder: null,
    branch: null,
    model: null,
    started: last,
    last,
    tail: reading.tail,
    pinned: false,
    archived: false,
  };
  const project = summary.repository === null || summary.repository === undefined ? '' : folderName(summary.repository);
  const item: InboxRow = { row, state: reading.state, status: statusOf(reading.state), project, recedes: !needsYou(reading.state), since: last, wakes: null, node };
  return { item, part: reading.part };
}

/**
 * The rows of the other nodes, in parts. This computer's own summaries are left out (its runner lists them), and so is
 * any ID the runner lists; with no way to tell which node is this computer, none is shown, as they could repeat.
 */
export function remoteParts(summaries: readonly ThreadSummary[], nodes: readonly ListedNode[], here: string | null, localIds: ReadonlySet<string>): InboxParts {
  const parts: Record<keyof InboxParts, InboxRow[]> = { pinned: [], active: [], working: [], snoozed: [], settled: [] };
  if (here === null) return parts;
  for (const summary of summaries) {
    if (summary.deviceId === here || localIds.has(summary.id)) continue;
    const read = remoteRow(summary, tagOf(summary.deviceId, nodes));
    if (read !== null) parts[read.part].push(read.item);
  }
  return parts;
}

/** The project filter holds folders of this computer; a remote thread matches the name of one of them. */
export function remoteInProjects(parts: InboxParts, chosen: ReadonlySet<string | null>): InboxParts {
  if (chosen.size === 0) return parts;
  const names = new Set([...chosen].map(folderName));
  const keep = (rows: readonly InboxRow[]): InboxRow[] => rows.filter((item) => names.has(item.project));
  return { ...parts, active: keep(parts.active), working: keep(parts.working), settled: keep(parts.settled) };
}

/** The parts of this computer's threads and of the other nodes in one list; this computer's rows take its tag. */
export function mixedIn(local: InboxParts, remote: InboxParts, here: NodeTag | null): InboxParts {
  const tag = (rows: readonly InboxRow[]): readonly InboxRow[] => (here === null ? rows : rows.map((item) => ({ ...item, node: here })));
  return sortParts({
    pinned: [...tag(local.pinned), ...remote.pinned],
    active: [...tag(local.active), ...remote.active],
    working: [...tag(local.working), ...remote.working],
    snoozed: [...tag(local.snoozed), ...remote.snoozed],
    settled: [...tag(local.settled), ...remote.settled],
  });
}

/** Whether the thread runs on another node: it opens read only and the runner's marks are off for it. */
export function isRemote(item: InboxRow): boolean {
  return item.node !== undefined && !item.node.here;
}

/** Whether a choice changes rows of which one runs on another node; copying an ID is all that stays. */
export function readOnly(items: readonly InboxRow[], kind: string): boolean {
  return kind !== 'copy' && items.some(isRemote);
}

/** Whether the menu of `item` is for a thread of another node, or for several rows of which one is. */
export function touchesRemote(item: InboxRow, chosen: ReadonlySet<string>, order: readonly InboxRow[]): boolean {
  if (isRemote(item)) return true;
  return chosen.size > 1 && chosen.has(item.row.id) && order.some((each) => chosen.has(each.row.id) && isRemote(each));
}

/** The menu of a row of another node: its ID to copy, and why the rest is off. */
export function remoteMenu(): readonly MenuEntry[] {
  return [
    { kind: 'choice', id: 'copy-id', label: 'Copy thread ID', icon: 'copy' },
    { kind: 'line' },
    { kind: 'group', label: READ_ONLY_WHY, reason: true },
  ];
}
