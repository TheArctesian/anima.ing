// @vitest-environment jsdom
import { afterEach, expect, it, vi } from 'vitest';
import { device, phoneFixture } from '../../nodes/workspace/recovery/phone.fixture';
import { observeProject, readProject } from './project';
import { recoveryScope } from '../remote/recovery';
import { remoteCodeApi } from '../api';
import { fakeHub } from '$lib/devices/hub.fixture';

afterEach(() => { localStorage.clear(); vi.useRealTimers(); });

it('reads interrupted work after long disconnection and stops after sign-out without replay', async () => {
  vi.useFakeTimers();
  const { setup, rows, mock } = phoneFixture();
  const label = { name: 'Clock', program: 'codex' as const };
  if (!rows[0]) throw new Error('Missing fixture');
  Object.assign(rows[0], { phoneProject: label });
  const target = { device, name: 'Desk', project: label.name, program: label.program };
  const { hub } = fakeHub({ MobileRemoteOperator: { me: { id: 'person' } } });
  const scope = recoveryScope('test', 'person', remoteCodeApi(hub));
  const report = vi.fn();
  const stop = observeProject(scope, setup.api, target, report);
  try {
    await vi.advanceTimersByTimeAsync(120000);
    expect(report).toHaveBeenLastCalledWith(expect.stringContaining('running'));
    expect(mock.requests).toHaveLength(5);
    expect(mock.requests.every((item) => item.operation === 'CodeWorkspaceInventory')).toBe(true);
    scope.close();
    await vi.advanceTimersByTimeAsync(60000);
    expect(mock.requests).toHaveLength(5);
  } finally { stop(); }
  expect(readProject('{')).toBeNull();
  expect(readProject(JSON.stringify(target))).toEqual(target);
});
