import { expect, it } from 'vitest';
import { LocalPreviewEndpoints } from './preview-endpoints';
import { serverLine } from '../../details/labels';

it('keeps the latest preview result for each numeric port in the exact worktree that opened it', () => {
  const endpoints = new LocalPreviewEndpoints();
  const first = { thread: 'one', worktree: '/project/first' };
  const second = { thread: 'two', worktree: first.worktree };
  const moved = { thread: first.thread, worktree: '/project/moved' };

  endpoints.observe(first, { port: 4321, phase: 'connected' });
  endpoints.observe(first, { port: 4321, phase: 'failed' });
  endpoints.observe(second, { port: 4321, phase: 'opened_externally' });
  endpoints.observe(first, { port: 65536, phase: 'connected' });

  expect(endpoints.for(first).map(serverLine)).toEqual(['Last preview failed']);
  expect(endpoints.for(second).map(serverLine)).toEqual(['Opened in system browser']);
  expect(endpoints.for(moved)).toEqual([]);
});
