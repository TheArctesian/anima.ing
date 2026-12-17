// @vitest-environment jsdom
import { expect, it } from 'vitest';
import { fakeHub } from '$lib/devices/hub.fixture';
import { readiness, runnerStatus } from './readiness';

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

it('TH232 distinguishes an overdue Code connection from the metrics feed and provider availability', async () => {
  const channel = { lastPollAt: '2026-12-10T12:00:00Z', fresh: false, files: false };
  const { hub, requests } = fakeHub({
    MobileRemoteTargets: { agentThreadStartTargets: [
      { device: 'native', program: 'codex', folder: 'example', expiresAt: new Date(Date.now() + 60_000).toISOString() },
    ] },
    MobileCodeConnection: { agentThreadConnection: channel },
    CodeSignInSources: { agentSignInSources: [] },
  });
  const state = await readiness(hub, 'native', false);
  expect(state).toMatchObject({ ready: false, channel });
  expect(state.programs[0].offered).toBe(false);
  expect(requests).toContainEqual({ operation: 'MobileCodeConnection', variables: { device: 'native' } });
});

it('separates offline, updating, unsupported and connected computers without a published project', async () => {
  const { hub } = fakeHub({
    MobileRemoteTargets: { agentThreadStartTargets: [] },
    MobileCodeConnection: { agentThreadConnection: { lastPollAt: '2026-12-10T12:00:00Z', fresh: true, files: true } },
    CodeSignInSources: { agentSignInSources: [] },
  });
  const state = await readiness(hub, 'native', false);
  const flags = { offline: false, daemon: true, stale: false, windows: false, updating: false };
  expect(runnerStatus(state, flags)).toContain('share a project folder');
  expect(runnerStatus(state, { ...flags, updating: true })).toContain('update in progress');
  expect(runnerStatus({ ...state, channel: null }, { ...flags, offline: true })).toContain('offline');
  expect(runnerStatus({ ...state, channel: null }, { ...flags, windows: true })).toContain('Windows');
});
