import { describe, expect, it, vi } from 'vitest';
import type { LocalHubResult, LocalHubStatus } from '$lib/desktop/local-hub/shell';
import type { Hub } from '$lib/hub/hub';
import type { ShellFacts } from '$lib/desktop/updater';
import { gatherFacts, readHubHere, type FactSources, type HubAnswer } from '../facts';

const SHOWN: ShellFacts = { hidden: false, stops: [] };

function sources(change: Partial<FactSources> = {}): FactSources {
  return {
    shell: () => Promise.resolve(SHOWN),
    hubHere: () => Promise.resolve(null),
    windowSessions: () => 0,
    activity: { lastInputAt: () => 0, unsavedText: () => false },
    ...change,
  };
}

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

  it('UPD-003: a shell that cannot say, or a hub here that cannot be read, gives no facts', async () => {
    expect(await gatherFacts(sources({ shell: () => Promise.resolve(null) }))).toBeNull();
    expect(await gatherFacts(sources({ hubHere: () => Promise.resolve<HubAnswer>('unknown') }))).toBeNull();
  });

  it('UPD-013: the hub here puts its sessions on the list and says that it stops', async () => {
    const facts = await gatherFacts(sources({ hubHere: () => Promise.resolve({ liveSessions: 2, builds: 1 }) }));
    expect(facts?.hubHere).toBe(true);
    expect(facts?.stops.map((stop) => stop.kind)).toEqual(['live-sessions', 'hub-builds']);
  });
});

const running = (value: Partial<LocalHubStatus>): (() => Promise<LocalHubResult<LocalHubStatus>>) => () =>
  Promise.resolve({ ok: true, value: { installed: true, running: true, ...value } });

function hubAt(origin: string, sessions: number, jobs: string[], fails = false): Hub {
  const request = vi.fn((document: unknown) => {
    if (fails) return Promise.resolve({ ok: false, error: { kind: 'network' } });
    const text = JSON.stringify(document);
    if (text.includes('LiveSessions')) {
      return Promise.resolve({ ok: true, value: { sessions: { edges: Array.from({ length: sessions }, () => ({ node: {} })) } } });
    }
    return Promise.resolve({ ok: true, value: { releases: { edges: [{ node: { jobs: jobs.map((state) => ({ state })) } }] } } });
  });
  return { address: { origin }, request, subscribe: vi.fn() } as unknown as Hub;
}

describe('the hub on this computer (UPD-003, ROL-020)', () => {
  it('UPD-003: no hub here, or a build that carries none, is no hub to wait for', async () => {
    expect(await readHubHere(hubAt('http://127.0.0.1:8443', 0, []), running({ running: false }))).toBeNull();
    const unavailable = () => Promise.resolve<LocalHubResult<LocalHubStatus>>({ ok: false, problem: 'unavailable', message: '' });
    expect(await readHubHere(hubAt('http://127.0.0.1:8443', 0, []), unavailable)).toBeNull();
  });

  it('UPD-003: the hub here counts its live sessions and the release builds that a builder holds', async () => {
    const hub = hubAt('http://127.0.0.1:8443', 2, ['QUEUED', 'CLAIMED', 'BUILDING', 'UPLOADING', 'PUBLISHED', 'FAILED']);
    expect(await readHubHere(hub, running({}))).toEqual({ liveSessions: 2, builds: 3 });
  });

  it('UPD-003: a hub here that the window is not signed in to, or that does not answer, cannot be read', async () => {
    expect(await readHubHere(hubAt('https://hub.example', 0, []), running({}))).toBe('unknown');
    expect(await readHubHere(hubAt('http://127.0.0.1:8443', 0, [], true), running({}))).toBe('unknown');
    const timedOut = () => Promise.resolve<LocalHubResult<LocalHubStatus>>({ ok: false, problem: 'timed-out', message: '' });
    expect(await readHubHere(hubAt('http://127.0.0.1:8443', 0, []), timedOut)).toBe('unknown');
  });
});
