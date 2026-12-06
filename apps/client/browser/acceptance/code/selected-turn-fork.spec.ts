import { expect, test, type BrowserContext } from '@playwright/test';
import { installDesktopShell } from '../../gallery/threads/desktop-shell';
import { HUB_ORIGIN } from '../../synthetic/access';
import { installSyntheticHub } from '../../synthetic/synthetic-hub';

const PARENT = '0190f000-0000-7000-8000-000000000021';
const CHILD = '0190f000-0000-7000-8000-000000000022';
const TURN = 'provider-first-turn';
const COMMIT = '9aac46cec0f5'.padEnd(40, '0');
const COMPLETION = 3;

interface ForkAction {
  call: string;
  thread?: string;
  parent?: string;
  turn_end?: number;
  fork?: { action: string; ticket?: string; checkpoint?: { turn_end: number; source_turn: string; commit: string } };
}

async function install(context: BrowserContext): Promise<void> {
  const row = (id: string, title: string, folder: string) => ({
    id, title, program: 'codex', folder, state: 'idle', mode: 'ask', started: '@-1', open: [],
    workspace: { kind: 'worktree', top: folder, branch: title },
  });
  await installDesktopShell(context, {
    rows: [], threads: {},
    running: [
      { ...row(PARENT, 'Original conversation', '/work/original'), writable_fork_capable: true },
      { ...row(CHILD, 'Writable child', '/work/child'), writable_fork: { parent: PARENT, source_turn: TURN } },
    ],
    listings: [{ thread: PARENT, title: 'Original conversation', started_by_anima: true, pinned: true }],
    updates: [
      { thread: PARENT, seq: 1, change: 'prompt', text: 'Check the sign-in button', source: 'person' },
      { thread: PARENT, seq: 2, change: 'said', event: { kind: 'message', text: 'The test now waits for the sign-in button.' } },
      { thread: PARENT, seq: COMPLETION, change: 'said', event: { kind: 'turn_ended', outcome: 'completed', source_turn: TURN } },
    ],
  });
  await context.addInitScript(({ parent, child, source, commit, completion }) => {
    const shell = Reflect.get(window, '__TAURI_INTERNALS__') as { invoke: (command: string, args?: { action?: ForkAction }) => Promise<unknown> };
    const invoke = shell.invoke;
    const requests: ForkAction[] = [];
    Reflect.set(window, 'forkRequests', requests);
    function forkReceipt(fork: NonNullable<ForkAction['fork']>): Promise<unknown> {
      if (fork.action === 'prepare' && fork.checkpoint?.source_turn === source && fork.checkpoint.turn_end === completion && fork.checkpoint.commit === commit) return Promise.resolve({ outcome: 'selected_fork', fork: { status: 'prepared', ticket: child } });
      if (fork.action === 'run' && fork.ticket === child) return Promise.resolve({ outcome: 'selected_fork', fork: { status: 'creating', ticket: child } });
      if (fork.action === 'status' && fork.ticket === child) return Promise.resolve({ outcome: 'selected_fork', fork: { status: 'ready', child } });
      return Promise.resolve({ outcome: 'refused', why: 'bad_value' });
    }
    shell.invoke = (command, args) => {
      const action = args?.action;
      if (command !== 'agent_runner_call' || action === undefined) return invoke(command, args);
      if (action.call === 'workspace_changes' && action.thread === parent && action.turn_end === completion) return Promise.resolve({ outcome: 'workspace_changes', result: {
        result: 'ready', turns: [1], checkpoint: { turn: 1, turn_end: completion, commit },
        changes: { additions: 0, deletions: 0, truncated: false, files: [] },
      } });
      if (action.call !== 'selected_fork' || action.parent !== parent || action.fork === undefined) return invoke(command, args);
      requests.push(action);
      return forkReceipt(action.fork);
    };
  }, { parent: PARENT, child: CHILD, source: TURN, commit: COMMIT, completion: COMPLETION });
  await (await installSyntheticHub(context)).signIn();
}

for (const width of [720, 1440]) {
  test(`a writable fork reviews one completed turn and checks one launch at ${String(width)}px`, async ({ context, page }, info) => {
    await page.setViewportSize({ width, height: 860 });
    await install(context);
    await page.goto(`${HUB_ORIGIN}/code`);
    const inbox = page.locator('aside[aria-label="Threads of this computer"]');
    const toggle = page.getByRole('button', { name: /Toggle the thread list/ });
    const original = inbox.locator(`[data-thread="${PARENT}"] button.main`);
    const fork = page.getByRole('button', { name: 'Fork from here' });
    if (!(await fork.isVisible())) {
      if (await inbox.getAttribute('inert') !== null) await toggle.click();
      await expect(inbox).not.toHaveAttribute('inert', '');
      await original.click();
    }
    const composer = page.locator('[contenteditable="true"]').first();
    await composer.fill('Unsent parent draft');
    await fork.press('Enter');
    await expect(page.getByText(/checkpoint 9aac46cec0f5/)).toBeVisible();
    await expect(composer).toHaveText('Unsent parent draft');
    await expect(page.getByRole('button', { name: 'Create fork' })).toBeFocused();
    expect(await page.evaluate(() => Reflect.get(window, 'forkRequests'))).toEqual([]);
    const opener = page.getByRole('button', { name: 'Open pull request page' });
    if (await opener.isVisible()) await page.keyboard.press('Escape');
    await page.screenshot({ animations: 'disabled', path: info.outputPath('selected-turn-fork-review.png') });
    await page.getByRole('button', { name: 'Create fork' }).press('Enter');
    await expect(page.getByText('The fork is still being prepared.', { exact: true })).toBeVisible();
    await page.getByRole('button', { name: 'Check fork status' }).press('Enter');
    await expect(page.getByText('Writable fork · isolated worktree')).toBeVisible();
    expect(await page.evaluate(() => (Reflect.get(window, 'forkRequests') as ForkAction[]).map(({ fork }) => fork?.action))).toEqual(['prepare', 'run', 'status']);
    if (await inbox.getAttribute('inert') !== null) await toggle.click();
    await expect(inbox).not.toHaveAttribute('inert', '');
    await original.click({ timeout: 10_000 });
    await expect(composer).toHaveText('Unsent parent draft');
  });
}
