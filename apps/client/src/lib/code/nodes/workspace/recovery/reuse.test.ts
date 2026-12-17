// @vitest-environment jsdom
import { mount, unmount } from 'svelte';
import { afterEach, expect, it, vi } from 'vitest';
import { fakeHub } from '$lib/devices/hub.fixture';
import type { Hub } from '$lib/hub/hub';
import { recoveryScope } from '../../../mobile/remote/recovery';
import { remoteCodeApi } from '../../../mobile/api';
import PhoneProject from '../PhoneProject.svelte';

let hub: Hub;
vi.mock('$lib/hub/context', () => ({ useHub: () => hub }));
let app: ReturnType<typeof mount> | undefined;

afterEach(async () => {
  if (app) await unmount(app);
  app = undefined;
  localStorage.clear();
});

function start(program: 'codex' | 'claude_code', state: 'ready' | 'expired' | 'denied' | 'changed' | 'other') {
  const device = crypto.randomUUID();
  const workspace = crypto.randomUUID();
  const source = crypto.randomUUID();
  const target = { device, program, source, name: 'Node', project: 'Clock' };
  const phoneProject = { name: target.project, program, source };
  const workspaces = [{
    workspace, phoneProject, state: 'completed', request: crypto.randomUUID(),
    action: { kind: 'start', generation: 1, memory_bytes: 2 ** 30, cpu_millis: 500, tasks: 256 },
    receipt: { failure: null, result: { workspace, generation: 1, phase: 'running', storageBytes: 2 ** 31 } },
  }];
  const grant = { source: state === 'changed' ? crypto.randomUUID() : source, available: state !== 'denied',
    expiresAt: new Date(Date.now() + (state === 'expired' ? -1 : 3600000)).toISOString() };
  const row = { workspace, generation: 1, ready: true, enabled: true, sharing: { [program]: grant },
    session: state === 'other' ? { request: crypto.randomUUID(), program: 'claude_code', pending: false } : null };
  const mock = fakeHub({
    MobileRemoteOperator: { me: { id: 'person' } },
    CodeWorkspaceInventory: { managedNodeWorkspaces: { device, available: true, workspaces } },
    CodeNodeWorkspaces: { managedCodeWorkspaces: [row] },
    CodeNodeSubmit: { get queueManagedCodeCommand(): string {
      const input = mock.requests.at(-1)?.variables['input'] as { request: string };
      return input.request;
    } },
  });
  hub = mock.hub;
  const scope = recoveryScope(hub.address.http, 'person', remoteCodeApi(hub));
  const open = vi.fn();
  app = mount(PhoneProject, { target: document.body, props: {
    target, task: 'Start a timer', scope, cancel: vi.fn(), open,
  } });
  return { mock, open, sent: () => mock.requests.filter((item) => item.operation === 'CodeNodeSubmit') };
}

it.each(['codex', 'claude_code'] as const)('reuses the matching live %s grant from a fresh phone', async (program) => {
  const { mock, open, sent } = start(program, 'ready');
  await vi.waitFor(() => expect(open).toHaveBeenCalledOnce());
  expect(sent()).toHaveLength(1);
  expect(mock.subscriptions).toHaveLength(0);
});

it.each(['expired', 'denied'] as const)('requests fresh authorization when a grant is %s', async (state) => {
  const { mock, sent } = start('codex', state);
  await vi.waitFor(() => expect(mock.listeners('CodeNodeProviderLogin')).toBe(1));
  expect(sent()).toHaveLength(0);
});

it.each(['changed', 'other'] as const)('blocks a mismatched provider or source (%s)', async (state) => {
  const { mock, sent } = start('codex', state);
  await vi.waitFor(() => expect(document.body.textContent).toContain('different sign-in or provider'));
  expect(sent()).toHaveLength(0);
  expect(mock.subscriptions).toHaveLength(0);
});
