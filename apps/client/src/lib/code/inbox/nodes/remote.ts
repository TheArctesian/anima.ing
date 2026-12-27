/**
 * The threads of the other nodes in the Code inbox (TH183, ruling "Mixed in + grouping"). Pure: the summaries of the hub,
 * the nodes and this computer go in; rows with the same parts as the local ones come out, by the same rule of the
 * shelves. A remote thread settles and snoozes through the hub; what only its own computer can do is off, with a reason.
 */
import type { MenuEntry } from '../../kit/menu';
import type { Marks } from '$lib/agent-threads/listing/shelf';
import type { ListedRow } from '$lib/agent-threads/listing/listing';
import { folderName, isProgram, type Tail } from '$lib/agent-threads/thread';
import type { ThreadSummary } from '../../mobile/api';
import { keepsMarks, marksOf } from '$lib/agent-threads/hub/marks.svelte';
import { manyMenu, markChoices, type Able } from '../actions';
import { arranged, sortParts, type Arranging, type InboxParts, type InboxRow } from '../inbox';
import { ON_HUB } from './place';
import type { ListedNode, NodeTag } from './tag';

/** The tag of a thread on the hub, which has no node (R-778). */
const HUB_TAG = 'hub';

/** Why pin, rename, archive and remove are off on a thread of another node. */
export const READ_ONLY_WHY = 'Pin, rename, archive or remove this thread on the computer that runs it.';

/** Why a thread of another node cannot settle: the hub is older than the marks. */
const OLDER_HUB_WHY = 'Update the hub to settle and snooze threads of other computers.';

/** What the summary of the hub says of the work of a thread, as the tail of a session says it on this computer. */
const TAILS: Readonly<Record<string, Tail>> = {
  needs_you: 'asks',
  starting: 'starting',
  working: 'running',
  idle: 'turn_ended',
  stopped: 'stopped',
  unknown: 'nothing',
};

/** The node a thread of the hub belongs to; a node the hub does not list yet keeps its ID and a plain name. */
export function tagOf(deviceId: string | null, nodes: readonly ListedNode[]): NodeTag {
  if (deviceId === null) return { id: HUB_TAG, name: ON_HUB, here: false };
  const known = nodes.find((node) => node.id === deviceId);
  return known === undefined ? { id: deviceId, name: 'Another computer', here: false } : { id: known.id, name: known.name, here: known.here };
}

/** The row of one summary; `null` for a program or a state that this build does not know. */
function remoteRow(summary: ThreadSummary): ListedRow | null {
  const tail = TAILS[summary.state];
  if (tail === undefined || !isProgram(summary.program)) return null;
  const last = new Date(summary.activityAt);
  return {
    id: summary.id, program: summary.program, title: summary.title, folder: null, branch: null, model: null,
    started: last, last, tail, pinned: false, archived: false,
  };
}

export interface RemoteThreads {
  readonly summaries: readonly ThreadSummary[];
  readonly nodes: readonly ListedNode[];
  /** The hub's ID of this computer; `null` while it is not known. */
  readonly here: string | null;
  /** The threads the runner of this computer lists. */
  readonly localIds: ReadonlySet<string>;
}

/**
 * The rows of the other nodes, in parts. This computer's own summaries are left out (its runner lists them), and so is
 * any ID the runner lists; with no way to tell which node is this computer, none is shown, as they could repeat.
 */
export function remoteParts({ summaries, nodes, here, localIds }: RemoteThreads, at: Pick<Arranging, 'now' | 'seen'>): InboxParts {
  const theirs = new Map(here === null ? [] : summaries
    .filter((summary) => summary.deviceId !== here && !localIds.has(summary.id))
    .map((summary) => [summary.id, summary] as const));
  const marks = new Map<string, Marks>();
  const prompted = new Map<string, Date>();
  for (const [id, summary] of theirs) {
    marks.set(id, marksOf(summary));
    if (summary.promptedAt !== undefined) prompted.set(id, new Date(summary.promptedAt));
  }
  const rows = [...theirs.values()].map(remoteRow).filter((row) => row !== null);
  const placed = (row: InboxRow): InboxRow => {
    const summary = theirs.get(row.row.id);
    if (summary === undefined) return row;
    return { ...row, project: summary.repository == null ? '' : folderName(summary.repository), node: tagOf(summary.deviceId ?? null, nodes), marked: keepsMarks(summary) };
  };
  return eachPart(arranged(rows, { ...at, marks, prompted }), (part) => part.map(placed));
}

function eachPart(parts: InboxParts, change: (rows: readonly InboxRow[]) => readonly InboxRow[]): InboxParts {
  return { pinned: change(parts.pinned), active: change(parts.active), working: change(parts.working), snoozed: change(parts.snoozed), settled: change(parts.settled) };
}

/** The project filter holds folders of this computer; a remote thread matches the name of one of them. */
export function remoteInProjects(parts: InboxParts, chosen: ReadonlySet<string | null>): InboxParts {
  if (chosen.size === 0) return parts;
  const names = new Set([...chosen].map(folderName));
  return eachPart(parts, (rows) => rows.filter((item) => names.has(item.project)));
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

/** Whether the thread runs on another node: it opens as the hub holds it, and its settle and snooze go through the hub. */
export function isRemote(item: InboxRow): boolean {
  return item.node !== undefined && !item.node.here;
}

/** Why settle, snooze and wake are off on `item`; `null` when they work. `runnerOff` is the reason of this computer's runner. */
export function marksOffWhy(item: InboxRow, runnerOff: string | null): string | null {
  if (!isRemote(item)) return runnerOff;
  return item.marked === true ? null : OLDER_HUB_WHY;
}

const MARKING: ReadonlySet<string> = new Set(['mark', 'snooze-menu', 'snooze-custom']);

/** Why a choice cannot change `items`, of which one runs on another node; `null` when it can. */
export function readOnlyWhy(items: readonly InboxRow[], kind: string): string | null {
  const remote = items.filter(isRemote);
  if (remote.length === 0 || kind === 'copy') return null;
  if (!MARKING.has(kind)) return READ_ONLY_WHY;
  return remote.every((item) => item.marked === true) ? null : OLDER_HUB_WHY;
}

/** The menu of a row of another node: settle and snooze, off with the reason on an older hub, its ID to copy, and why the rest is off. */
export function remoteMenu(item: InboxRow, shelf: Pick<Able, 'settled' | 'snoozed'>, snooze: readonly MenuEntry[]): readonly MenuEntry[] {
  const why = marksOffWhy(item, null);
  return [
    ...markChoices(item, { ...shelf, marks: why === null }, snooze),
    ...(why === null ? [] : [{ kind: 'group', label: why, reason: true } as const]),
    { kind: 'line' },
    { kind: 'choice', id: 'copy-id', label: 'Copy thread ID', icon: 'copy' },
    { kind: 'line' },
    { kind: 'group', label: READ_ONLY_WHY, reason: true },
  ];
}

/** The menu of a multi-selection; with a thread of another node in it, only settle and snooze act on all of them. */
export function selectionMenu(items: readonly InboxRow[], able: Pick<Able, 'listing' | 'marks' | 'why'>, snooze: readonly MenuEntry[]): readonly MenuEntry[] {
  if (!items.some(isRemote)) return manyMenu(items, able, snooze);
  const refused = readOnlyWhy(items, 'mark');
  const here = able.marks || items.every(isRemote);
  const entries = manyMenu(items, { listing: false, marks: here && refused === null, why: here ? (refused ?? '') : able.why }, snooze);
  return [...entries, { kind: 'group', label: READ_ONLY_WHY, reason: true }];
}
