import { describe, expect, it } from 'vitest';
import type { ShellFacts } from '$lib/desktop/updater';
import { gatherFacts, type FactSources } from '../facts';
import { isIdle } from '../idle';
import { restartLines, THREADS_CONTINUE_LINE } from '../stops';

const SHOWN: ShellFacts = { hidden: false, stops: [], hubHere: null };

function sources(change: Partial<FactSources> = {}): FactSources {
  return {
    shell: () => Promise.resolve(SHOWN),
    windowSessions: () => 0,
    activity: { lastInputAt: () => 0, unsavedText: () => false },
    ...change,
  };
}

const withHub = (hubHere: ShellFacts['hubHere']): Partial<FactSources> => ({
  shell: () => Promise.resolve({ ...SHOWN, hubHere }),
});

describe('reading the facts (UPD-003)', () => {
  it('UPD-003: input and a session that come while the shell answers are seen by the same look', async () => {
    let lastInput = 0;
    let sessions = 0;
    const facts = await gatherFacts(
      sources({
        shell: async () => {
          await Promise.resolve();
          lastInput = 9_000;
          sessions = 1;
          return SHOWN;
        },
        windowSessions: () => sessions,
        activity: { lastInputAt: () => lastInput, unsavedText: () => false },
      }),
    );
    expect(facts?.lastInputAt).toBe(9_000);
    expect(facts?.stops).toEqual([{ kind: 'live-sessions', count: 1, everyOperator: false }]);
  });

  it('UPD-003, R-896: a shell that cannot say, or a hub here that did not answer the shell, gives no facts', async () => {
    expect(await gatherFacts(sources({ shell: () => Promise.resolve(null) }))).toBeNull();
    expect(await gatherFacts(sources(withHub('unknown')))).toBeNull();
  });

  it('UPD-013, R-896: the hub here, as the shell asked it, puts its sessions on the list and says that it stops', async () => {
    const facts = await gatherFacts(sources({ ...withHub({ liveSessions: 2, builds: 1 }), windowSessions: () => 1 }));
    expect(facts?.hubHere).toBe(true);
    expect(facts?.stops).toEqual([
      { kind: 'live-sessions', count: 2, everyOperator: true },
      { kind: 'hub-builds', count: 1 },
    ]);
  });

  it('UPD-003, R-896: a hub here with no session and no build lets the app be idle, and still says that it stops', async () => {
    const facts = await gatherFacts(sources(withHub({ liveSessions: 0, builds: 0 })));
    expect(facts?.hubHere).toBe(true);
    expect(facts?.stops).toEqual([]);
  });

  it('UPD-003, UPD-013, R-899: a VPN exit that other devices use is on the list, so the banner names it and the app does not restart by itself', async () => {
    const facts = await gatherFacts(sources({ shell: () => Promise.resolve({ ...SHOWN, hidden: true, stops: ['shared-exit'] }) }));
    expect(facts?.stops).toEqual([{ kind: 'shared-exit' }]);
    // The window is hidden, so the person is away at once (UPD-003): only the list keeps the app from restarting.
    expect(facts !== null && isIdle(facts, 0)).toBe(false);
    expect(restartLines(facts?.stops ?? [], false)).toEqual([
      'Ends the VPN exit that other devices use through this computer.',
      THREADS_CONTINUE_LINE,
    ]);
  });
});
