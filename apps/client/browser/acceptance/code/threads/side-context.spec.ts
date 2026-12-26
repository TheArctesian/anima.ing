import type { Page } from '@playwright/test';
import { expect, test } from '../../../test-hub';
import { installDesktopShell } from '../../../gallery/threads/desktop-shell';
import { CHILD, PARENT } from '../../../gallery/code-shell/reply-workspace';
import { HUB_ORIGIN } from '../../../synthetic/access';

const turn = 'completed-source';
const parent = {
  id: PARENT, title: 'Review the index', program: 'codex', mode: 'ask', folder: '/projects/demo', state: 'idle',
  started: '@-5', ended: null, open: [], side_chat_capable: true,
};
const child = {
  ...parent, id: CHILD, title: 'Side question', mode: 'plan', side_chat_capable: false,
  lineage: { parent: PARENT, source_turn: turn },
};
const question = 'Does the index cover the new query?';

test.use({ signedIn: true, reducedMotion: 'reduce' });

async function openSide(page: Page) {
  await installDesktopShell(page.context(), {
    rows: [], threads: {}, running: [parent], updates: [],
    listings: [{ thread: PARENT, pinned: true, started_by_anima: true, archived: false, removed: false, title: null }],
  });
  await page.goto(HUB_ORIGIN + '/code');
  await page.getByRole('button').filter({ hasText: parent.title }).first().press('Enter');
  await expect(page.getByRole('heading', { name: parent.title })).toBeVisible();
  await page.evaluate(({ parent, child, turn, question }) => {
    interface Action { call: string; parent?: string; source_turn?: string }
    const shell = Reflect.get(window, '__TAURI_INTERNALS__') as {
      invoke: (command: string, args?: { action?: Action }) => Promise<unknown>;
    };
    const invoke = shell.invoke;
    const started = new Date().toISOString();
    let opened = false;
    shell.invoke = (command, args) => {
      const action = args?.action;
      if (command === 'agent_runner_call' && action?.call === 'side_chat') {
        if (opened || action.parent !== parent.id || action.source_turn !== turn) throw new Error('Unexpected fork');
        opened = true;
        return Promise.resolve({ outcome: 'started', thread: child.id, folder: child.folder });
      }
      if (opened && action?.call === 'list') {
        return Promise.resolve({ outcome: 'threads', threads: [{ ...parent, started }, { ...child, started }] });
      }
      return invoke(command, args);
    };
    function emit(seq: number, change: Record<string, unknown>) {
      window.dispatchEvent(new CustomEvent('gallery-runner-update', { detail: { thread: parent.id, seq, ...change } }));
    }
    emit(101, { change: 'prompt', source: 'person', text: question });
    emit(102, { change: 'said', event: { kind: 'message', text: 'Check the join.', parent: null } });
    emit(103, { change: 'said', event: { kind: 'turn_ended', outcome: 'completed', source_turn: turn } });
  }, { parent, child, turn, question });
  const opener = page.getByRole('button', { name: 'Side Chat from this turn' });
  await opener.press('Enter');
  const pane = page.getByRole('region', { name: 'Side Chat pane' });
  const source = pane.getByText('Source turn', { exact: true });
  await source.press('Enter');
  await expect(pane.getByRole('blockquote')).toHaveText(question);
  return { pane, source, opener, close: pane.getByRole('button', { name: 'Close Side Chat pane' }) };
}

async function changeSource(page: Page, seq: number, parentId: string, source: string) {
  await page.evaluate(({ child, seq, parentId, source }) => {
    const row = { ...child, started: new Date().toISOString(), lineage: { parent: parentId, source_turn: source } };
    window.dispatchEvent(new CustomEvent('gallery-runner-update', {
      detail: { thread: child.id, seq, change: 'state', state: row.state, row },
    }));
  }, { child, seq, parentId, source });
}

test('Source turn hides a stale excerpt and recovers without reopening Side Chat', async ({ page }) => {
  await page.setViewportSize({ width: 1280, height: 900 });
  const { pane, source, opener, close } = await openSide(page);
  await changeSource(page, 201, PARENT, 'not-loaded');
  await expect(pane.getByRole('blockquote')).toHaveCount(0);
  await expect(pane.getByText('The source prompt isn’t in the loaded history.')).toBeVisible();
  await expect(source).toBeFocused();
  await page.screenshot({ path: test.info().outputPath('missing.png') });
  await changeSource(page, 202, PARENT, turn);
  await expect(pane.getByRole('blockquote')).toHaveText(question);
  await page.screenshot({ path: test.info().outputPath('restored.png') });
  await close.press('Enter');
  await expect(pane).toBeHidden();
  await expect(opener).toBeFocused();
});

test('A late foreign parent removes the child draft and preserves keyboard exit', async ({ page }) => {
  await page.setViewportSize({ width: 960, height: 800 });
  const { pane, opener, close } = await openSide(page);
  const draft = pane.getByRole('textbox', { name: /^Message/ });
  await draft.fill('Only for this child');
  await changeSource(page, 201, '0190a000-0000-7000-8000-000000000079', turn);
  await expect(pane.getByRole('status')).toHaveText('This Side Chat is unavailable.');
  await expect(draft).toHaveCount(0);
  await expect(pane.getByRole('blockquote')).toHaveCount(0);
  await expect(close).toBeFocused();
  await page.screenshot({ path: test.info().outputPath('foreign.png') });
  await page.keyboard.press('Enter');
  await expect(pane).toBeHidden();
  await expect(opener).toBeFocused();
});

test('Invalidating an inactive Side Chat leaves the parent editor focused', async ({ page }) => {
  await page.setViewportSize({ width: 1280, height: 900 });
  const { pane } = await openSide(page);
  const editor = page.locator('.canvas').first().getByRole('textbox', { name: /^Message/ });
  await editor.fill('Keep this in the parent');
  await changeSource(page, 201, '0190a000-0000-7000-8000-000000000079', turn);
  await expect(pane.getByRole('status')).toHaveText('This Side Chat is unavailable.');
  await expect(editor).toBeFocused();
  await expect(editor).toHaveText('Keep this in the parent');
});
