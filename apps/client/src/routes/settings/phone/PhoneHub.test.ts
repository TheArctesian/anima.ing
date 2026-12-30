// @vitest-environment jsdom
import { flushSync, mount, unmount } from 'svelte';
import { expect, it, vi } from 'vitest';
import { failure, fakeHub, ok } from '$lib/access/access.fixture';
import { TOKEN_UNREADABLE } from '$lib/hub/hub';
import PhoneHub from './PhoneHub.svelte';

const context = vi.hoisted(() => ({ hub: undefined as unknown }));
vi.mock('$lib/hub/context', () => ({ useHub: () => context.hub }));

it.each([
  [ok({ me: { id: '1', username: 'owner', totpEnabled: false } }), 'Reachable'],
  [failure('UNAUTHENTICATED'), 'Reachable'],
  [failure('FORBIDDEN'), 'Reachable'],
  [failure('INTERNAL'), 'Reachable'],
  [failure('malformed'), 'Unknown'],
  [{ ok: false, error: TOKEN_UNREADABLE }, 'Unknown'],
  [{ ok: false, error: { code: 'UNAVAILABLE', message: 'Gateway' } }, 'Unknown'],
  [failure('unreachable'), 'Unreachable'],
] as const)('DS-14: the hub row shows the check and its result (case %#)', async (answer, expected) => {
  context.hub = fakeHub({ Me: answer }).hub;
  const target = document.createElement('div');
  const app = mount(PhoneHub, { target });
  try {
    flushSync();
    const status = target.querySelector('[role="status"]');
    expect(status?.textContent?.trim()).toBe('Checking…');
    expect(target.textContent).toContain('hub.example.org');
    await vi.waitFor(() => expect(status?.textContent?.trim()).toBe(expected));
    const dot = status?.querySelector('.dot');
    expect(dot?.classList.contains('up')).toBe(expected === 'Reachable');
    expect(dot?.classList.contains('down')).toBe(expected === 'Unreachable');
  } finally {
    await unmount(app);
  }
});
