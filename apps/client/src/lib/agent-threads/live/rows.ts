/** The threads that the runner drives beside the threads read from session files: one list, one row each (THR-056). Pure. */

import type { Listing } from '../listing/listing';
import type { Tail, ThreadRow } from '../thread';
import type { RunState } from './run';
import type { LiveThread } from './timeline';

const TAILS: Readonly<Record<RunState, Tail>> = {
  needs_you: 'asks',
  starting: 'starting',
  working: 'running',
  idle: 'turn_ended',
  stopped: 'stopped',
  unknown: 'nothing',
};

/** A driven thread as a row of the list: its state is what its program reports, not a reading of a file. */
export function liveRow(thread: LiveThread): ThreadRow {
  const row = thread.row;
  const ready = row.lineage != null && row.state === 'idle' && row.lastTurn == null && thread.asks.length === 0;
  return {
    id: row.id,
    program: row.program,
    title: row.title === '' ? null : row.title,
    folder: row.folder,
    branch: null,
    model: row.model,
    started: row.started,
    last: thread.last,
    // A tree held at its rate waits for the person at its root (THR-110).
    tail: thread.asks.length > 0 || row.treeHeld !== undefined ? 'asks' : ready ? 'nothing' : TAILS[row.state],
    ...(ready ? { sideChatReady: true } : {}),
  };
}

/** Driven threads first; a driven thread's own session file is left out, as Claude Code takes the thread's ID as its session. */
export function mergedRows(files: readonly ThreadRow[], live: readonly LiveThread[]): readonly ThreadRow[] {
  const driven = new Set(live.flatMap((thread) => [thread.row.id, ...(thread.row.session === null ? [] : [thread.row.session])]));
  return [...live.map(liveRow), ...files.filter((row) => !driven.has(row.id))];
}

/** The runner's threads and the session IDs it recorded when it started them. */
export function startedThreadIds(listings: Iterable<Listing>, threads: Iterable<LiveThread>): ReadonlySet<string> {
  const ids = new Set([...listings].filter((listing) => listing.startedByAnima).map((listing) => listing.thread));
  for (const { row } of threads) {
    ids.add(row.id);
    if (row.session !== null) ids.add(row.session);
  }
  return ids;
}
