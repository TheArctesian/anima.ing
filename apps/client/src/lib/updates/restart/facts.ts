import { releasesApi } from '$lib/builds/view/api';
import type { LocalHubResult, LocalHubStatus } from '$lib/desktop/local-hub/shell';
import type { ShellFacts } from '$lib/desktop/updater';
import type { BuildJobState } from '$lib/hub/generated/graphql';
import { isOnThisComputer, type Hub } from '$lib/hub/hub';
import { liveSessionsApi } from '$lib/sessions/live/api';
import type { IdleFacts } from './idle';
import { restartStops, type HubHere } from './stops';
import type { Activity } from './activity';

/** The hub on this computer: its counts, `null` when it does not run here, `unknown` when it runs and cannot be read. */
export type HubAnswer = HubHere | null | 'unknown';

/** Where the idle rule reads each fact (UPD-003). */
export interface FactSources {
  readonly shell: () => Promise<ShellFacts | null>;
  readonly hubHere: () => Promise<HubAnswer>;
  /** The live sessions that are open in this window. */
  readonly windowSessions: () => number;
  readonly activity: Pick<Activity, 'lastInputAt' | 'unsavedText'>;
}

/**
 * Reads the facts, the slow ones first: the input, the typed text and the sessions of the window are read after the
 * shell and the hub answered, so a person who comes back or a session that starts while they answer is seen.
 */
export async function gatherFacts(sources: FactSources): Promise<IdleFacts | null> {
  const [shell, hub] = await Promise.all([sources.shell(), sources.hubHere()]);
  if (shell === null || hub === 'unknown') return null;
  const stops = restartStops({ shell, windowSessions: sources.windowSessions(), hubHere: hub });
  return {
    lastInputAt: sources.activity.lastInputAt(),
    hidden: shell.hidden,
    unsavedText: sources.activity.unsavedText(),
    stops,
    hubHere: hub !== null,
  };
}

/** A release build that a builder holds: the restart of the hub breaks its lease (BLD-026). */
const BUILDING: ReadonlySet<BuildJobState> = new Set<BuildJobState>(['CLAIMED', 'BUILDING', 'UPLOADING']);
/** Enough to count for the banner; one is enough to wait. */
const SESSIONS_READ = 100;

/**
 * Counts the live sessions and builds of the hub on this computer. The client reads them from the hub it is signed in
 * to, so a hub here that is not that hub cannot be read: the app then does not restart by itself.
 */
export async function readHubHere(
  hub: Hub,
  local: () => Promise<LocalHubResult<LocalHubStatus>>,
): Promise<HubAnswer> {
  const status = await local();
  if (!status.ok) return status.problem === 'unavailable' || status.problem === 'not-carried' ? null : 'unknown';
  if (!status.value.running) return null;
  if (!isOnThisComputer(hub.address)) return 'unknown';
  const [sessions, releases] = await Promise.all([liveSessionsApi(hub).list(SESSIONS_READ), releasesApi(hub).list()]);
  if (!sessions.ok || !releases.ok) return 'unknown';
  const builds = releases.value.flatMap((release) => release.jobs).filter((job) => BUILDING.has(job.state)).length;
  return { liveSessions: sessions.value.length, builds };
}
