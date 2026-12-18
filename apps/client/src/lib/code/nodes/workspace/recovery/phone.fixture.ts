import { vi } from 'vitest';
import { fakeHub } from '$lib/devices/hub.fixture';
import { nodeCodeApi } from '../../api';
import type { Setup } from '../phone';

export const device = crypto.randomUUID();
export const workspace: string = crypto.randomUUID();
export const key = 'anima.phone.workspace:' + JSON.stringify(['https://hub.test/graphql', 'person', device, 'codex']);
export const start = { kind: 'start', generation: 1, memory_bytes: 2 ** 30, cpu_millis: 500, tasks: 256 };

export function record(id: string, request: string, action: { kind: string }) {
  const running = action.kind === 'start';
  return { workspace: id, request, action, state: 'completed', receipt: { failure: null, result: {
    workspace: id, generation: running ? 1 : 0, phase: running ? 'running' : 'prepared', storageBytes: 2 ** 31,
  } } };
}

export function phoneFixture(enabled = true, target = device) {
  const rows = [record(workspace, crypto.randomUUID(), { ...start })];
  const offers = [{ workspace, generation: 1, enabled, ready: true }];
  const mock = fakeHub({
    MobileRemoteOperator: { me: { id: 'person' } },
    CodeWorkspaceInventory: { managedNodeWorkspaces: { device: target, available: true, workspaces: rows } },
    CodeNodeWorkspaces: { managedCodeWorkspaces: offers },
    CodeNodeSubmit: { get queueManagedCodeCommand(): string {
      const input = mock.requests.at(-1)?.variables['input'] as { request: string };
      return input.request;
    } },
  });
  const hub = mock.hub;
  localStorage.setItem(key, workspace);
  localStorage.setItem(key + ':enabled', workspace);
  const setup: Setup = {
    storage: localStorage, device, key, api: nodeCodeApi(hub), signal: new AbortController().signal,
    authorize: async () => true, progress: vi.fn(),
  };
  return { mock, setup, rows, offers };
}
