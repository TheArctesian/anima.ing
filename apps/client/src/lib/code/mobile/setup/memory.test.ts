import { preferredNode } from '../launch/targets';
import { expect, it, vi } from 'vitest';
import { fakeHub } from '$lib/devices/hub.fixture';
import { remoteCodeApi } from '../api';
import { recoveryScope } from '../remote/recovery';

it('isolates draft text by conversation and drops it and the target on an account change', async () => {
  const api = remoteCodeApi(fakeHub({ MobileRemoteOperator: { me: { id: 'other' } } }).hub);
  const invalidate = vi.fn();
  const scope = recoveryScope('hub', 'me', api, invalidate);
  scope.togglePin('a');
  scope.saveDraft('', 'start');
  scope.saveDraft('a', 'one');
  scope.saveDraft('b', 'two');
  scope.rememberTarget('studio');
  expect(scope.draft('a')).toBe('one');
  expect(scope.draft('b')).toBe('two');
  expect(scope.draft('')).toBe('start');
  expect((await scope.authorize()).ok).toBe(false);
  scope.saveDraft('a', 'late');
  expect(scope.draft('a')).toBe('');
  expect(scope.draft('')).toBe('');
  expect(scope.target).toBeNull();
  expect(scope.pins.size).toBe(0);
  expect(invalidate).toHaveBeenCalledOnce();
});

it('recovers the selected provider after a rename without following the old name to another computer', () => {
  const saved = JSON.stringify({ device: 'one', name: 'Office', program: 'claude_code' });
  const other = { device: 'two', name: 'Office', program: 'claude_code' } as const;
  const renamed = { ...other, device: 'one', name: 'Lab' };
  const nodes = [other, { ...renamed, program: 'codex' as const }];
  expect(preferredNode(nodes, saved)).toBeUndefined();
  expect(preferredNode([...nodes, renamed], saved)).toBe(renamed);
  expect(preferredNode(nodes, 'invalid')).toBeUndefined();
});
