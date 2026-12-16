// @vitest-environment jsdom
import { expect, it } from 'vitest';
import { fakeHub } from '$lib/devices/hub.fixture';
import { readiness } from './readiness';

it('separates a permitted sign-in source from a usable execution target', async () => {
  const { hub } = fakeHub({
    MobileRemoteTargets: { agentThreadStartTargets: [{ device: 'other', program: 'codex' }] },
    CodeSignInSources: { agentSignInSources: [
      { deviceId: 'source', state: 'SIGNED_IN', program: 'claude_code', copy: 'PERMITTED' },
    ] },
  });
  const result = await readiness(hub, 'source', false);
  expect(result.ready).toBe(false);
  expect(result.programs[1]).toMatchObject({ offered: false, signIn: 'Signed in · sharing allowed' });
});

it('reports an owned session and an authorized external source separately from capacity', async () => {
  const { hub } = fakeHub({
    MobileRemoteTargets: { agentThreadStartTargets: [] },
    CodeSignInSources: { agentSignInSources: [
      { deviceId: 'other', state: 'SIGNED_IN', program: 'codex', copy: 'PERMITTED' },
    ] },
    CodeWorkspaceInventory: { managedNodeWorkspaces: { available: true, device: 'node', workspaces: [],
      capacity: { storageBytes: 0, memoryBytes: 2 ** 30, cpuMillis: 1000, tasks: 256 } } },
    CodeNodeWorkspaces: { managedCodeWorkspaces: [
      { workspace: 'one', generation: 1, enabled: true, ready: true, session: { program: 'codex', request: 'start', pending: false } },
    ] },
  });
  const result = await readiness(hub, 'node', true);
  expect(result).toMatchObject({ ready: true, sessions: 1, room: false });
  expect(result.programs[0]).toMatchObject({ signIn: 'No confirmed sign-in', sources: 1 });
});
