// @vitest-environment jsdom
import { mount, unmount } from 'svelte';
import { expect, it, vi } from 'vitest';
import { fakeHub } from '$lib/devices/hub.fixture';
import { nodeCodeApi } from './api';
import ProviderLogin from './ProviderLogin.svelte';
import { workspaces } from './receipts';

const source = '0190a000-0000-7000-8002-000000000001';
const device = '0190a000-0000-7000-8002-000000000002';
const row = { workspace: crypto.randomUUID(), generation: 3, enabled: true, ready: true };
const grant = { source, available: false, expiresAt: '2026-12-01T00:00:00Z' };

it('retains access per provider and accepts older workspace inventories', () => {
  expect(workspaces([row])?.[0]?.sharing).toBeUndefined();
  const sharing = { claude_code: grant, codex: { ...grant, available: true } };
  expect(workspaces([{ ...row, sharing }])?.[0]?.sharing).toEqual(sharing);
});

it('reconnects only after a tap and never resubmits a prompt on renewal', async () => {
  const mock = fakeHub({});
  const ready = vi.fn();
  const component = mount(ProviderLogin, { target: document.body, props: {
    api: nodeCodeApi(mock.hub), device, workspace: row, provider: 'codex', source,
    reconnect: 'Studio laptop', onready: ready,
  } });
  try {
    await vi.waitFor(() => expect(document.body.textContent).toContain('Studio laptop'));
    expect(mock.listeners('CodeNodeProviderLogin')).toBe(0);
    document.querySelector('button')?.click();
    await vi.waitFor(() => expect(mock.listeners('CodeNodeProviderLogin')).toBe(1));
    mock.push('CodeNodeProviderLogin', { managedCodeProviderLogin: { state: 'succeeded' } });
    await vi.waitFor(() => expect(ready).toHaveBeenCalledTimes(1));
    expect(mock.requests.some((r) => r.operation === 'CodeNodeSubmit')).toBe(false);
  } finally { await unmount(component); }
});
