import type { ShellFacts } from '$lib/desktop/updater';
import type { IdleFacts } from './idle';
import { restartStops } from './stops';
import type { Activity } from './activity';

/** Where the idle rule reads each fact (UPD-003). */
export interface FactSources {
  /** The window, the stops of the exit and the hub on this computer, which the shell asks itself (R-896). */
  readonly shell: () => Promise<ShellFacts | null>;
  /** The live sessions that are open in this window. */
  readonly windowSessions: () => number;
  readonly activity: Pick<Activity, 'lastInputAt' | 'unsavedText'>;
}

/**
 * Reads the facts, the slow one first: the input, the typed text and the sessions of the window are read after the
 * shell answered, so a person who comes back or a session that starts while it answers is seen.
 */
export async function gatherFacts(sources: FactSources): Promise<IdleFacts | null> {
  const shell = await sources.shell();
  if (shell === null || shell.hubHere === 'unknown') return null;
  const hubHere = shell.hubHere;
  const stops = restartStops({ shell, windowSessions: sources.windowSessions(), hubHere });
  return {
    lastInputAt: sources.activity.lastInputAt(),
    hidden: shell.hidden,
    unsavedText: sources.activity.unsavedText(),
    stops,
    hubHere: hubHere !== null,
  };
}
