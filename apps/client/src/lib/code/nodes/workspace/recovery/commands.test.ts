// @vitest-environment jsdom
import { mount, unmount } from 'svelte';
import { afterEach, expect, it, vi } from 'vitest';
import { fakeHub } from '$lib/devices/hub.fixture';
import { endTransitionsAtOnce } from '$lib/devices/transitions.fixture';
import type { Hub } from '$lib/hub/hub';
import { nodeCodeApi } from '../../api';
import NodeCode from '../../NodeCode.svelte';
import { NodeSession } from '../../session.svelte';

endTransitionsAtOnce();
let hub: Hub;
vi.mock('$lib/hub/context', () => ({ useHub: () => hub }));
afterEach(() => localStorage.clear());

const device = crypto.randomUUID();
const workspace = { workspace: crypto.randomUUID(), generation: 3, ready: true, enabled: true };
const action = { call: 'start', prompt: 'private prompt' };

it('recovers the initial computer list on reconnect without sending work', async () => {
  const answers: Record<string, unknown> = { CodeNodeWorkspaces: { managedCodeWorkspaces: [workspace] } };
  const mock = fakeHub(answers);
  hub = mock.hub;
  const app = mount(NodeCode, { target: document.body, props: { phone: true } });
  try {
    await vi.waitFor(() => expect(document.querySelector('[role=alert]')).toBeTruthy());
    answers.DeviceHosts = { devices: { edges: [{ node: { id: device, name: 'Studio' } }], pageInfo: { hasNextPage: false } } };
    window.dispatchEvent(new Event('online'));
    await vi.waitFor(() => expect(document.body.textContent).toContain('Studio'));
    expect(mock.requests.filter((r) => r.operation === 'CodeNodeSubmit')).toHaveLength(0);
  } finally { await unmount(app); }
});

it.each(['CONFLICT', 'FORBIDDEN', 'VALIDATION', 'UNAUTHENTICATED', 'unserved'])('releases a new command after explicit %s', async (code) => {
  const mock = fakeHub({ CodeNodeSubmit: { code, message: 'Check access.' } });
  const api = nodeCodeApi(mock.hub);
  const session = new NodeSession(api, localStorage, 'commands');
  expect(await session.send(device, workspace, action)).toBe(false);
  expect(session.error).toBe('Check access.');
  expect(new NodeSession(api, localStorage, 'commands').intents).toEqual([]);
  expect(mock.requests).toHaveLength(1);
});

it.each(['unreachable', 'INTERNAL', 'malformed', 'wrong-id'])('holds an ambiguous %s command until a matching receipt arrives', async (code) => {
  const answers: Record<string, unknown> = {
    CodeNodeSubmit: code === 'wrong-id' ? { queueManagedCodeCommand: crypto.randomUUID() } : { code, message: 'Unknown' },
  };
  const mock = fakeHub(answers);
  const api = nodeCodeApi(mock.hub);
  const first = new NodeSession(api, localStorage, 'commands');
  expect(await first.send(device, workspace, action)).toBe(false);
  expect(localStorage.getItem('commands')).not.toContain(action.prompt);
  const next = new NodeSession(api, localStorage, 'commands');
  const intent = next.intents[0];
  if (!intent) throw new Error('Missing recovery identity');
  const held = { ...intent, state: 'completed', result: null };
  answers.CodeNodeReceipt = { managedCodeCommand: { ...held, generation: 2 } };
  await next.refresh();
  expect(next.receipts[intent.request]?.state).toBe('unresolved');
  expect(await next.send(device, workspace, action)).toBe(false);
  answers.CodeNodeReceipt = { managedCodeCommand: held };
  await next.refresh();
  expect(next.receipts[intent.request]?.state).toBe('completed');
  expect(mock.requests.filter((r) => r.operation === 'CodeNodeSubmit')).toHaveLength(1);
});
