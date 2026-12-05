// @vitest-environment jsdom
import { flushSync, mount, tick, unmount } from 'svelte';
import { afterEach, expect, it, vi } from 'vitest';
import { LiveThreads } from '$lib/agent-threads/live/live.svelte';
import { outcomeFrom, type Outcome, type Said, type Update } from '$lib/agent-threads/live/run';
import ThreadFiles from './ThreadFiles.svelte';

const THREAD = '0190a000-0000-7000-8000-000000000001';
const OTHER = '0190a000-0000-7000-8000-000000000002';
const ROOT = '/work/example';
const NOW = new Date('2026-12-04T10:00:00Z');
let app: ReturnType<typeof mount> | undefined;
let stop: (() => void) | undefined;

afterEach(async () => {
  if (app !== undefined) await unmount(app);
  app = undefined;
  stop?.();
  stop = undefined;
  document.body.replaceChildren();
});

function decoded(raw: unknown): Outcome {
  return outcomeFrom(raw) ?? expect.fail('Invalid fixture reply');
}

function content(text: string): Outcome {
  return decoded({ outcome: 'workspace_file', result: { result: 'text', text, truncated: false } });
}

async function openFiles(reply: (path: string) => Promise<Outcome> = async (path) => content('Content of ' + path), program = 'claude_code') {
  let update: ((value: Update) => void) | undefined;
  const files: string[] = [];
  const row = { program, title: 'Example', state: 'working', folder: ROOT, mode: 'ask',
    started: NOW.toISOString(), open: [], workspace: { kind: 'worktree', top: ROOT }, preview_files: true, local_terminal_capable: true };
  const live = new LiveThreads({
    call: async (action) => {
      if (action.call === 'workspace_file') {
        expect(action.thread).toBe(THREAD);
        files.push(action.path);
        return reply(action.path);
      }
      if (action.call === 'files') return decoded({ outcome: 'files', paths: [{ path: 'manual.ts', folder: false }], more: false });
      if (action.call === 'list') return decoded({ outcome: 'threads', threads: [{ ...row, id: THREAD }, { ...row, id: OTHER }] });
      return decoded({ outcome: 'listings', listings: [] });
    },
    watch: async (onUpdate, onLink) => {
      update = onUpdate;
      onLink(true);
      return () => { update = undefined; };
    },
    notify: async () => undefined,
  }, () => ({ front: true, chosen: THREAD }), () => NOW);
  stop = await live.begin();
  const thread = live.threads.get(THREAD) ?? expect.fail('Missing thread');
  app = mount(ThreadFiles, { target: document.body, props: { live, row: thread.row } });
  await tick();
  let seq = 0;
  const send = (event: Said, thread = THREAD) => update?.({ thread, seq: ++seq, change: { change: 'said', event } });
  function tool(name: string, file: string, { failed = false, done = true, thread = THREAD } = {}): string {
    const id = String(seq);
    send({ kind: 'tool_call', id, name, input: JSON.stringify({ file_path: file }) }, thread);
    if (done) send({ kind: 'tool_output', id, output: 'complete', failed }, thread);
    return id;
  }
  return { files, send, tool };
}

function button(name: string): HTMLButtonElement {
  return [...document.querySelectorAll<HTMLButtonElement>('button')].find((element) => (element.ariaLabel ?? element.textContent.trim()) === name) ?? expect.fail('Missing button ' + name);
}

it('follows only new successful file tools from the selected worktree after opt-in', async () => {
  const { files, send, tool } = await openFiles();
  tool('Read', ROOT + '/old.ts');
  const follow = button('Follow Claude Code');
  expect(follow.ariaPressed).toBe('false');
  follow.click();
  flushSync();
  expect(follow.ariaPressed).toBe('true');
  tool('Read', ROOT + '/other-thread.ts', { thread: OTHER });
  tool('Read', ROOT + '-sibling/not-here.ts');
  tool('Edit', ROOT + '/../not-here.ts');
  tool('Read', 'relative.ts');
  tool('Bash', ROOT + '/command.ts');
  tool('Write', ROOT + '/failed.ts', { failed: true });
  const id = tool('Read', ROOT + '/source.ts', { done: false });
  await tick();
  expect(files).toEqual([]);
  send({ kind: 'tool_output', id, output: 'complete', failed: false });
  await vi.waitFor(() => { expect(document.body.textContent).toContain('Content of source.ts'); });
  expect(files).toEqual(['source.ts']);
});

it('preserves the latest file and pauses on returning to the file list', async () => {
  const older = Promise.withResolvers<Outcome>();
  const paused = Promise.withResolvers<Outcome>();
  const { files, tool } = await openFiles(async (path) => {
    if (path === 'older.ts') return older.promise;
    if (path === 'paused.ts') return paused.promise;
    return content('Content of ' + path);
  });
  const follow = button('Follow Claude Code');
  follow.click();
  tool('Read', ROOT + '/older.ts');
  await vi.waitFor(() => { expect(files).toEqual(['older.ts']); });
  tool('Edit', ROOT + '/newer.ts');
  await vi.waitFor(() => { expect(document.body.textContent).toContain('Content of newer.ts'); });
  older.resolve(content('Older reply'));
  await tick();
  expect(document.body.textContent).not.toContain('Older reply');
  tool('Write', ROOT + '/paused.ts');
  await vi.waitFor(() => { expect(files).toContain('paused.ts'); });
  button('Back to files').click();
  await vi.waitFor(() => { expect(follow.ariaPressed).toBe('false'); });
  button('manual.ts').click();
  await vi.waitFor(() => { expect(document.body.textContent).toContain('Content of manual.ts'); });
  paused.resolve(content('Paused reply'));
  tool('Read', ROOT + '/after-pause.ts');
  await tick();
  expect(document.body.textContent).toContain('Content of manual.ts');
  expect(files).toEqual(['older.ts', 'newer.ts', 'paused.ts', 'manual.ts']);

  button('Jump to live').click();
  await vi.waitFor(() => { expect(document.body.textContent).toContain('Content of after-pause.ts'); });
  expect(follow.ariaPressed).toBe('true');
  tool('Edit', ROOT + '/next.ts');
  await vi.waitFor(() => { expect(document.body.textContent).toContain('Content of next.ts'); });
  expect(files.slice(-2)).toEqual(['after-pause.ts', 'next.ts']);
});

it('jumps to the latest completed file operation when tools finish out of order', async () => {
  const { files, send, tool } = await openFiles();
  const slower = tool('Read', ROOT + '/slower.ts', { done: false });
  const follow = button('Follow Claude Code');
  follow.click();
  tool('Edit', ROOT + '/quicker.ts');
  await vi.waitFor(() => { expect(files).toEqual(['quicker.ts']); });

  follow.click();
  send({ kind: 'tool_output', id: slower, output: 'complete', failed: false });
  await tick();
  expect(files).toEqual(['quicker.ts']);
  button('Jump to live').click();
  await vi.waitFor(() => { expect(document.body.textContent).toContain('Content of slower.ts'); });
  expect(files).toEqual(['quicker.ts', 'slower.ts']);
});

it('follows completed Codex file changes within the selected worktree', async () => {
  const { files, send } = await openFiles(undefined, 'codex');
  button('Follow Codex').click();
  const complete = (id: string, changedPaths: string[], failed = false, name = 'patch') => {
    send({ kind: 'tool_call', id, name, input: ROOT + '/unverified.ts' });
    send({ kind: 'tool_output', id, output: ROOT + '/unverified.ts', failed, changedPaths });
  };
  complete('failed-patch', [ROOT + '/failed.ts'], true);
  complete('shell', [ROOT + '/shell.ts'], false, 'command');
  complete('text-only', []);
  complete('other-root', [ROOT + '-sibling/other.ts', ROOT + '/../escape.ts', 'relative.ts']);
  await tick();
  expect(files).toEqual([]);

  complete('edit', [ROOT + '-sibling/other.ts', ROOT + '/source.ts']);
  await vi.waitFor(() => { expect(document.body.textContent).toContain('Content of source.ts'); });
  expect(files).toEqual(['source.ts']);
});
