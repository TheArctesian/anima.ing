import { graphql } from '$lib/hub/generated';
import type {
  AgentThreadMarkInput, MobileLegacyThreadInboxQuery, MobileLegacyThreadSnapshotQuery, MobileMarkedThreadFragment,
} from '$lib/hub/generated/graphql';
import { needsNewerHub, type Hub, type HubError, type HubResult, type Sink } from '$lib/hub/hub';
import type { MarkChange } from '$lib/agent-threads/listing/shelf';

graphql(`
  fragment MobileThreadSummary on AgentThreadSummary {
    id
    deviceId
    onHub
    program
    state
    title
    activityAt
    repository
    question { request text choices }
  }
`);

graphql(`
  fragment MobileMarkedThread on AgentThreadSummary {
    ...MobileThreadSummary
    promptedAt
    marks { settledAt unsettledAt snoozedAt snoozedUntil wokeAt }
  }
`);

const Inbox = graphql(`
  query MobileThreadInbox($after: String) {
    agentThreads(after: $after) {
      nodes { ...MobileMarkedThread }
      pageInfo { hasNextPage endCursor }
    }
  }
`);
const LegacyInbox = graphql(`
  query MobileLegacyThreadInbox($after: String) {
    agentThreads(after: $after) {
      nodes { ...MobileThreadSummary }
      pageInfo { hasNextPage endCursor }
    }
  }
`);

const Snapshot = graphql(`
  query MobileThreadSnapshot($id: ID!) {
    agentThread(id: $id) {
      summary { ...MobileMarkedThread }
      entries { sequence content }
      lastSequence
    }
  }
`);
const LegacySnapshot = graphql(`
  query MobileLegacyThreadSnapshot($id: ID!) {
    agentThread(id: $id) {
      summary { ...MobileThreadSummary }
      entries { sequence content }
      lastSequence
    }
  }
`);

const Summary = graphql(`
  query MobileThreadSummaryRefresh($id: ID!) {
    agentThread(id: $id) {
      summary { ...MobileMarkedThread }
      lastSequence
    }
  }
`);
const LegacySummary = graphql(`
  query MobileLegacyThreadSummaryRefresh($id: ID!) {
    agentThread(id: $id) {
      summary { ...MobileThreadSummary }
      lastSequence
    }
  }
`);

const History = graphql(`
  query MobileThreadHistory($id: ID!, $beforeSequence: String!) {
    agentThreadHistory(id: $id, beforeSequence: $beforeSequence) { sequence content }
  }
`);

const Mark = graphql(`
  mutation MobileMarkThread($thread: ID!, $change: AgentThreadMarkInput!) {
    markAgentThread(thread: $thread, change: $change) { ...MobileMarkedThread }
  }
`);

const Entries = graphql(`
  subscription MobileThreadEntries($id: ID!, $afterSequence: String!) {
    agentThreadEntries(id: $id, afterSequence: $afterSequence) {
      sequence
      content
    }
  }
`);

type LegacyPage = MobileLegacyThreadInboxQuery['agentThreads'];
type LegacySnapshotOf = NonNullable<MobileLegacyThreadSnapshotQuery['agentThread']>;

/** A thread as the hub lists it. A hub that keeps no marks sends neither its marks nor its newest prompt. */
export type ThreadSummary = LegacyPage['nodes'][number] & Partial<Pick<MobileMarkedThreadFragment, 'promptedAt' | 'marks'>>;
type ThreadPage = Omit<LegacyPage, 'nodes'> & { nodes: ThreadSummary[] };
export type ThreadSnapshot = Omit<LegacySnapshotOf, 'summary'> & { summary: ThreadSummary };
export type ThreadEntry = ThreadSnapshot['entries'][number];

/** How long a hub that refused the newer fields is read as an older one: it can be updated while the app is open. */
const OLDER_FOR_MS = 5 * 60_000;

const NO_HISTORY: HubError = { code: 'unserved', message: 'Update the hub to read earlier turns.' };

function markInput(change: MarkChange): AgentThreadMarkInput {
  switch (change.change) {
    case 'settle': return { kind: change.on ? 'SETTLE' : 'UNSETTLE' };
    case 'snooze': return { kind: 'SNOOZE', until: change.until.toISOString() };
    case 'wake': return { kind: 'WAKE' };
  }
}

function threadOf<T>(result: HubResult<{ agentThread?: T | null }>): HubResult<T | null> {
  return result.ok ? { ok: true, value: result.value.agentThread ?? null } : result;
}

export function mobileCodeApi(hub: Hub, now: () => number = Date.now) {
  /** The hub refused the newer fields: it is read as an older hub until this time. */
  let olderUntil = Number.NEGATIVE_INFINITY;
  const older = (): boolean => now() < olderUntil;
  function refused<T>(result: HubResult<T>): boolean {
    if (result.ok || !needsNewerHub(result.error)) return false;
    olderUntil = now() + OLDER_FOR_MS;
    return true;
  }
  async function served<T>(newer: () => Promise<HubResult<T>>, legacy: () => Promise<HubResult<T>>): Promise<HubResult<T>> {
    if (!older()) {
      const result = await newer();
      if (!refused(result)) return result;
    }
    return legacy();
  }
  return {
    async inbox(after: string | null): Promise<HubResult<ThreadPage>> {
      const result = await served<{ agentThreads: ThreadPage }>(() => hub.request(Inbox, { after }), () => hub.request(LegacyInbox, { after }));
      return result.ok ? { ok: true, value: result.value.agentThreads } : result;
    },
    async snapshot(id: string) {
      return threadOf(await served<{ agentThread?: ThreadSnapshot | null }>(() => hub.request(Snapshot, { id }), () => hub.request(LegacySnapshot, { id })));
    },
    async summary(id: string) {
      return threadOf(await served<{ agentThread?: Omit<ThreadSnapshot, 'entries'> | null }>(() => hub.request(Summary, { id }), () => hub.request(LegacySummary, { id })));
    },
    /** The entries just before `beforeSequence`, in order; none at the start of the thread. */
    async history(id: string, beforeSequence: string): Promise<HubResult<readonly ThreadEntry[]>> {
      if (older()) return { ok: false, error: NO_HISTORY };
      const result = await hub.request(History, { id, beforeSequence });
      if (refused(result)) return { ok: false, error: NO_HISTORY };
      return result.ok ? { ok: true, value: result.value.agentThreadHistory } : result;
    },
    async mark(thread: string, change: MarkChange): Promise<HubResult<ThreadSummary>> {
      const result = await hub.request(Mark, { thread, change: markInput(change) });
      return result.ok ? { ok: true, value: result.value.markAgentThread } : result;
    },
    follow(id: string, cursor: () => string, sink: Sink<ThreadEntry>) {
      // The socket serializes its subscription variables again when it retries.
      return hub.subscribe(Entries, { id, get afterSequence() { return cursor(); } }, {
        next: (value) => { sink.next(value.agentThreadEntries); },
        error: sink.error,
        complete: sink.complete,
      });
    },
  };
}

export type MobileCodeApi = ReturnType<typeof mobileCodeApi>;
