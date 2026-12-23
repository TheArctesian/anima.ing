import { describe, expect, it } from 'vitest';
import { fakeHub } from '$lib/devices/hub.fixture';
import { mobileCodeApi } from './api';

const OLDER = { code: 'unserved', message: 'The hub does not serve this field.' };
const PAGE = { agentThreads: { nodes: [{ id: 'a' }], pageInfo: { hasNextPage: false, endCursor: null } } };
const operations = (fake: ReturnType<typeof fakeHub>): string[] => fake.requests.map(({ operation }) => operation);

describe('threads of a hub that is older than the marks', () => {
  it('reads the inbox and a thread by the queries the hub serves, and asks the newer ones only once', async () => {
    const fake = fakeHub({
      MobileThreadInbox: OLDER, MobileLegacyThreadInbox: PAGE,
      MobileLegacyThreadSnapshot: { agentThread: { summary: { id: 'a' }, entries: [], lastSequence: '0' } },
    });
    const api = mobileCodeApi(fake.hub);
    expect(await api.inbox(null)).toEqual({ ok: true, value: PAGE.agentThreads });
    expect((await api.inbox('next')).ok).toBe(true);
    expect((await api.snapshot('a')).ok).toBe(true);
    expect(operations(fake)).toEqual(['MobileThreadInbox', 'MobileLegacyThreadInbox', 'MobileLegacyThreadInbox', 'MobileLegacyThreadSnapshot']);
  });

  it('asks the newer ones again after some minutes, so an app that stays open sees the update of the hub', async () => {
    let now = 0;
    const answers: Record<string, unknown> = { MobileThreadInbox: OLDER, MobileLegacyThreadInbox: PAGE, MobileThreadHistory: { agentThreadHistory: [] } };
    const fake = fakeHub(answers);
    const api = mobileCodeApi(fake.hub, () => now);
    await api.inbox(null);
    answers['MobileThreadInbox'] = PAGE;
    now = 4 * 60_000;
    expect((await api.history('a', '64')).ok).toBe(false);
    now = 6 * 60_000;
    expect((await api.inbox(null)).ok).toBe(true);
    expect((await api.history('a', '64')).ok).toBe(true);
    expect(operations(fake)).toEqual(['MobileThreadInbox', 'MobileLegacyThreadInbox', 'MobileThreadInbox', 'MobileThreadHistory']);
  });

  it('says to update the hub for earlier turns, without a request it cannot serve', async () => {
    const fake = fakeHub({ MobileThreadInbox: OLDER, MobileLegacyThreadInbox: PAGE });
    const api = mobileCodeApi(fake.hub);
    await api.inbox(null);
    expect(await api.history('a', '64')).toEqual({ ok: false, error: { code: 'unserved', message: 'Update the hub to read earlier turns.' } });
    expect(operations(fake)).not.toContain('MobileThreadHistory');
  });

  it('does not take a hub that is away for an older one', async () => {
    const fake = fakeHub({ MobileLegacyThreadInbox: PAGE });
    expect((await mobileCodeApi(fake.hub).inbox(null)).ok).toBe(false);
    expect(operations(fake)).toEqual(['MobileThreadInbox']);
  });
});

it('sends each change of the marks in the words of the hub', async () => {
  const fake = fakeHub({ MobileMarkThread: { markAgentThread: { id: 'a' } } });
  const api = mobileCodeApi(fake.hub);
  const until = new Date('2026-12-24T09:00:00Z');
  await api.mark('a', { change: 'settle', on: true });
  await api.mark('a', { change: 'settle', on: false });
  await api.mark('a', { change: 'snooze', until });
  await api.mark('a', { change: 'wake' });
  expect(fake.requests.map(({ variables }) => variables['change'])).toEqual([
    { kind: 'SETTLE' }, { kind: 'UNSETTLE' }, { kind: 'SNOOZE', until: '2026-12-24T09:00:00.000Z' }, { kind: 'WAKE' },
  ]);
});
