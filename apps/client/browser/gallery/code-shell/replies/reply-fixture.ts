import { expect, type Page } from '@playwright/test';
import { CHILD, PARENT, PATCH, SOURCE_LINE, SOURCE_PATH } from '../reply-workspace';

const STORED = '0190a000-0000-7000-8000-000000000073';
export const BEFORE = 'data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAIAAAABACAIAAABdtOgoAAAAxElEQVR4nO3RQQ2EAADEQKzw5YUUrKAJoyfiHpsmk1RB5/jeJ9153emO+UEA+4kAws0PAthPBBAOAAAA6eYHAewnAggHAACAdPODAPYTAYQDAABAuvlBAPuJAMIBAAAg3fwggP1EAOEAAACQbn4QwH4igHAAAABINz8IYD8RQDgAAACkmx8EsJ8IIBwAAADSzQ8C2E8EEA4AAADp5gcB7CcCCAcAAIB084MA9hMBhAMAAEC6+UEA+4kAwgEAACDd/OCf/QBig/G05ItkfwAAAABJRU5ErkJggg==';
const AFTER = 'data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAIAAAABACAIAAABdtOgoAAAAxElEQVR4nO3RQQ2EAADEQKzw5YUNhKIBeyfiHpsmk1RB53jeL9153emO+UEA+4kAws0PAthPBBAOAAAA6eYHAewnAggHAACAdPODAPYTAYQDAABAuvlBAPuJAMIBAAAg3fwggP1EAOEAAACQbn4QwH4igHAAAABINz8IYD8RQDgAAACkmx8EsJ8IIBwAAADSzQ8C2E8EEA4AAADp5gcB7CcCCAcAAIB084MA9hMBhAMAAEC6+UEA+4kAwgEAACDd/OCf/QDd7AH/dsQFXAAAAABJRU5ErkJggg==';
const FENCE = '```';
const PARENT_TURN = 'parent-turn';

const reply = [
  FENCE + 'anima-compare-v1',
  JSON.stringify({ before: { src: BEFORE, alt: 'Warm header' }, after: { src: AFTER, alt: 'Blue header' }, fallback: 'The header changed.' }),
  FENCE, '', FENCE + 'anima-chart-v1',
  JSON.stringify({ title: 'Editor timings', unit: 'ms', categories: ['Open', 'Search'], series: [{ label: 'Before', values: [215, 82] }, { label: 'After', values: [144, 76] }], fallback: 'The editor got faster.' }),
  FENCE, '', FENCE + 'mermaid',
  'flowchart LR\nEditor[Editor] --> Cache[Syntax cache]\nCache --> Parser[Parser]',
  FENCE, '', FENCE + 'mermaid',
  'flowchart LR\nA --> B\nB --> A',
  FENCE,
].join('\n');

function row(id: string, title: string) {
  return {
    id, title, program: 'codex', mode: 'ask', folder: '/projects/fixture/worktree', state: 'idle', started: '@-1', side_chat_capable: id === PARENT,
    ended: null, open: [], ...(id === CHILD ? { lineage: { parent: PARENT, source_turn: 'parent-turn' } } : {
      preview_files: true, local_terminal_capable: true, workspace: { kind: 'worktree', top: '/projects/fixture/worktree', branch: 'code/timings' },
    }),
  };
}

export function scenario(docking = false) {
  const running = [row(PARENT, 'Source comparison'), ...(docking ? [] : [row(CHILD, 'Side comparison')])];
  const stored = {
    id: STORED, title: 'Stored comparison', program: 'codex', folder: '/projects/fixture/worktree',
    started: '@-180', last: '@-4', tail: 'turn_ended', branch: 'main', model: null,
  };
  return {
    rows: [stored], threads: { [STORED]: { ...stored, prompts: 1, dropped: 0, entries: [
      { kind: 'prompt', at: '@-5', text: 'Compare the changes.', images: 0 },
      { kind: 'reply', at: '@-4', text: reply },
      { kind: 'turn_end', at: '@-4', stopped: false },
    ] } }, running, updates: [], files: [{ path: SOURCE_PATH, folder: false }],
    listings: [...running, stored].map(({ id }) => ({
      thread: id, started_by_anima: true, pinned: true, archived: false, title: null, removed: false,
    })),
  };
}

export async function select(page: Page, name: RegExp): Promise<void> {
  const toggle = page.getByRole('button', { name: /^Toggle the thread list/ });
  await expect(toggle).toBeVisible();
  if (await toggle.getAttribute('aria-pressed') === 'false') await toggle.press('Enter');
  const item = page.getByRole('list', { name: 'Threads', exact: true }).getByRole('button').filter({ hasText: name }).first();
  if (name.source === 'Side comparison' && !(await item.isVisible())) {
    const expand = page.getByRole('button', { name: 'Expand child threads of Source comparison' });
    if (await expand.isVisible()) await expand.press('Enter');
  }
  if (name.source === 'Stored comparison' && !(await item.isVisible())) {
    const settled = page.getByRole('button', { name: /^Settled [1-9]/ });
    if (await settled.isVisible() && await settled.getAttribute('aria-expanded') === 'false') await settled.press('Enter');
  }
  await item.press('Enter');
  await expect(page.getByRole('heading', { name })).toBeVisible();
}

export async function connectFixture(page: Page, id: string, docking = false): Promise<void> {
  await page.evaluate(({ id, reply, docking, parent, child, sourceTurn, path, line, patch }) => {
    interface Action { call: string; thread: string; size: number; bytes?: string; text?: string; attachments?: string[]; parent?: string; source_turn?: string }
    const calls: Action[] = [];
    Reflect.set(window, '__replyAttachmentCalls', calls);
    const shell = Reflect.get(window, '__TAURI_INTERNALS__') as {
      invoke: (command: string, args?: { action?: Action }) => Promise<unknown>;
    };
    const invoke = shell.invoke;
    let opened = false;
    function readEvidence(action: Action): Promise<unknown> | undefined {
      // These synthetic turns start above sequence one but have no earlier transcript.
      if (action.call === 'earlier' && (action.thread === parent.id || action.thread === child.id)) {
        return Promise.resolve({ outcome: 'earlier', updates: [] });
      }
      if (action.call !== 'workspace_file' && action.call !== 'workspace_changes') return undefined;
      if (action.thread !== parent.id) throw new Error('Workspace reads must use the parent thread');
      if (action.call === 'workspace_file') return Promise.resolve({
        outcome: 'workspace_file', result: { result: 'text', text: ['before', line, 'after'].join('\n'), truncated: false },
      });
      return Promise.resolve({ outcome: 'workspace_changes', result: {
        result: 'ready', turns: [1], changes: { files: [{ path, kind: 'modified', additions: 1, deletions: 1, patch, binary: false }], additions: 1, deletions: 1, truncated: false },
      } });
    }
    shell.invoke = (command, args) => {
      const action = args?.action;
      if (command !== 'agent_runner_call' || action === undefined) return invoke(command, args);
      if (['side_chat', 'attach', 'send', 'queue', 'unattach'].includes(action.call)) calls.push(action);
      if (docking && action.call === 'side_chat') {
        if (action.parent !== parent.id || action.source_turn !== sourceTurn) throw new Error('Unexpected Side Chat source');
        opened = true;
        return Promise.resolve({ outcome: 'started', thread: child.id, folder: child.folder });
      }
      if (docking && opened && action.call === 'list') {
        const started = new Date().toISOString();
        return Promise.resolve({ outcome: 'threads', threads: [{ ...parent, state: 'working', started }, { ...child, started }] });
      }
      const evidence = readEvidence(action);
      if (evidence !== undefined) return evidence;
      if (action.call === 'attach') return Promise.resolve({ outcome: 'attached', id: 'fixture-crop', received: action.size });
      return invoke(command, args);
    };
    const publish = (seq: number, change: Record<string, unknown>): void => {
      window.dispatchEvent(new CustomEvent('gallery-runner-update', { detail: { thread: id, seq, ...change } }));
    };
    publish(150, { change: 'prompt', source: 'person', text: 'Compare the changes.' });
    publish(151, { change: 'said', event: { kind: 'message', text: reply, parent: null } });
    publish(152, { change: 'said', event: { kind: 'turn_ended', outcome: 'completed', source_turn: sourceTurn } });
    if (docking) {
      publish(153, { change: 'state', state: 'working', row: { ...parent, started: new Date().toISOString(), state: 'working' } });
      publish(154, { change: 'prompt', source: 'person', text: 'Keep the parent working.' });
      publish(155, { change: 'said', event: { kind: 'text_delta', text: 'Parent is still streaming.' } });
    }
  }, { id, reply, docking, parent: row(PARENT, 'Source comparison'), child: row(CHILD, 'Side comparison'), sourceTurn: PARENT_TURN, path: SOURCE_PATH, line: SOURCE_LINE, patch: PATCH });
}
