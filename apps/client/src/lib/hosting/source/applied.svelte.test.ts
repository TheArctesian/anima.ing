// @vitest-environment jsdom
import { flushSync, mount, unmount } from 'svelte';
import { expect, it, vi } from 'vitest';
import type { HubResult } from '$lib/hub/hub';
import AppliedSource from './AppliedSource.svelte';
import type { AppliedRepositorySource, ReadApplied } from './api';

it('H87 keeps prior-device applied evidence out after selection changes', async () => {
  const incoming = Promise.withResolvers<HubResult<AppliedRepositorySource | null>>();
  const old = 'a'.repeat(40);
  const current = 'b'.repeat(40);
  const at = '2026-12-12T08:40:00Z';
  const read = vi.fn<ReadApplied>()
    .mockReturnValueOnce(incoming.promise)
    .mockResolvedValueOnce({ ok: true, value: null })
    .mockResolvedValueOnce({ ok: true, value: { commit: current, settledAt: at } });
  const props = $state({ read, applicationId: 'application', deviceId: 'first' });
  const target = document.createElement('div');
  const instance = mount(AppliedSource, { target, props });
  try {
    await settle();
    props.deviceId = 'second';
    await settle();
    expect(target.textContent).toContain('Unavailable');
    expect(target.querySelector('time')).toBeNull();

    props.applicationId = 'next application';
    await settle();
    incoming.resolve({ ok: true, value: { commit: old, settledAt: at } });
    await settle();
    expect(target.textContent).toContain(current);
    expect(target.textContent).not.toContain(old);
    expect(target.querySelector('time')?.dateTime).toBe(at);
    expect(read.mock.calls).toEqual([['application', 'first'], ['application', 'second'], ['next application', 'second']]);
  } finally {
    await unmount(instance);
  }
});

async function settle(): Promise<void> {
  flushSync();
  await Promise.resolve();
  flushSync();
}
