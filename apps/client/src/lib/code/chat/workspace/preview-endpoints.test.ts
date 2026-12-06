import { expect, it } from 'vitest';
import { Terminal } from '@xterm/xterm';
import { renderedLine } from '$lib/sessions/screen/operator/rendered-line';
import { LocalPreviewEndpoints } from './preview-endpoints';
import { rememberPreview, rememberedPreview } from '../../panel/browser/embedded/memory';
import { serverLine } from '../../details/labels';
import { reportedPorts } from '../../panel/terminal/local/reported-ports';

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

it('restores port and viewport only for their original thread and registered worktree', () => {
  const first = { thread: 'memory-thread', worktree: '/project/primary' };
  const second = { thread: 'memory-thread', worktree: '/project/secondary' };
  const foreign = { thread: 'unrelated-thread', worktree: first.worktree };
  rememberPreview(first, { port: '4323', preset: 'iphone-14-pro-max' });
  expect(rememberedPreview(second)).toEqual({});
  expect(rememberedPreview(foreign)).toEqual({});

  rememberPreview(second, { port: '4520' });
  expect(rememberedPreview(first)).toEqual({ port: '4323', preset: 'iphone-14-pro-max' });
  expect(rememberedPreview(second)).toEqual({ port: '4520' });
});

it('reports a complete rendered loopback endpoint in the owning worktree without upgrading its availability', async () => {
  const endpoints = new LocalPreviewEndpoints();
  const owner = { thread: 'one', worktree: '/project/one' };
  const other = { thread: 'other', worktree: '/project/other' };
  const terminal = new Terminal({ cols: 21, rows: 6, allowProposedApi: true });
  let mounted = true;
  const report = reportedPorts({ ...owner, session: 'script' }, (entry) => endpoints.report(owner, entry), () => mounted);
  terminal.onLineFeed(() => {
    const line = renderedLine(terminal.buffer.active);
    if (line !== undefined) report?.(line);
  });
  const write = (text: string) => new Promise<void>((resolve) => terminal.write(text, resolve));
  try {
    await write('Server listening: \u001b[32mhttp://localhost:43');
    expect(endpoints.for(owner)).toEqual([]);
    await write('21/\u001b[0m\r\nhttp://localhost:4322/path?fixture=opaque\r\nhttp://127.0.0.1:4323@bad.test\r\nhttp://localhost:65536\r\n');
    expect(endpoints.for(owner)).toEqual([
      { id: 'preview-4322', port: 4322, observation: 'terminal_reported', reportedBy: 'script' },
      { id: 'preview-4321', port: 4321, observation: 'terminal_reported', reportedBy: 'script' },
    ]);
    expect(endpoints.for(other)).toEqual([]);

    endpoints.report(other, { ...owner, terminal: 'script', port: 4324 });
    endpoints.observe(owner, { port: 4321, phase: 'failed' });
    await write('http://localhost:4321/\r\n');
    mounted = false;
    await write('http://localhost:4325/\r\n');
    expect(endpoints.for(owner).map(serverLine)).toEqual(['Last preview failed', 'Reported by terminal']);
    expect(endpoints.for(other)).toEqual([]);
  } finally {
    terminal.dispose();
  }
});
