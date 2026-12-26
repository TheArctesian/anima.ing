import { expect, test, type BrowserContext, type Locator, type Page } from '@playwright/test';
import { installDesktopShell } from '../../gallery/threads/desktop-shell';
import { HUB_ORIGIN } from '../../synthetic/access';
import { installSyntheticHub } from '../../synthetic/synthetic-hub';

const thread = '0190f000-0000-7000-8000-000000000073';
const request = 'review-notes';
const title = 'Review notes';
const changes = Array.from({ length: 30 }, (_, i) => '+ Note ' + String(i + 1));
const diff = ['--- a/notes.txt', '+++ b/notes.txt', '+ Release\u202E notes', ...changes].join('\r\n');

async function install(context: BrowserContext): Promise<void> {
  await installDesktopShell(context, {
    rows: [], threads: {},
    running: [{ id: thread, title, program: 'codex', folder: '/work/release',
      state: 'needs_you', mode: 'ask', started: '@-1', open: [request] }],
    listings: [{ thread, title, started_by_anima: true, pinned: true }],
    updates: [
      { thread, seq: 1, change: 'prompt', text: 'Review the release notes.', source: 'person' },
      { thread, seq: 2, change: 'asked', request,
        detail: { id: 'r-1', kind: 'file_change', tool: 'item-1', subject: 'Update notes.txt', diff, session_rules: [], questions: [] } },
    ],
  });
  await (await installSyntheticHub(context)).signIn();
}

async function open(page: Page, touch: boolean): Promise<void> {
  await page.goto(`${HUB_ORIGIN}/code`);
  if (touch) await page.getByRole('button', { name: /Toggle the thread list/ }).tap();
  const row = page.getByRole('button', { name: /^Codex Pinned\. Review notes/ });
  if (touch) {
    await row.tap();
    await expect(row).not.toBeInViewport();
  } else await row.press('Enter');
  await page.evaluate(() => {
    const shell = Reflect.get(window, '__TAURI_INTERNALS__') as { invoke: (name: string, args?: Record<string, unknown>) => Promise<unknown> };
    const invoke = shell.invoke;
    const decisions: unknown[] = [];
    Reflect.set(window, 'approvalDecisions', decisions);
    shell.invoke = (name, args) => {
      const action = args?.['action'] as { call?: string } | undefined;
      if (name !== 'agent_runner_call' || action?.call !== 'answer') return invoke(name, args);
      decisions.push(action);
      return Promise.resolve({ outcome: 'ok' });
    };
  });
}

async function expectTouchTarget(button: Locator): Promise<void> {
  // Menu items scale into place during the normal-motion popover transition.
  await expect.poll(async () => {
    const box = await button.boundingBox();
    return box ? Math.min(box.width, box.height) : 0;
  }).toBeGreaterThanOrEqual(44);
}

async function activate(button: Locator, touch: boolean): Promise<void> {
  if (touch) {
    await expectTouchTarget(button);
    await button.tap();
  } else await button.press('Enter');
}

async function inspectPatch(group: Locator, touch: boolean): Promise<void> {
  const patch = group.getByRole('group', { name: 'Patch' });
  const expand = group.getByRole('button', { name: 'Show more' });
  await expect(patch).toHaveText(diff.split('\r\n').slice(0, 12).join('\n').replace('\u202E', '⟦U+202E⟧') + '…');
  await expect(expand).toHaveAttribute('aria-expanded', 'false');
  await activate(expand, touch);
  const collapse = group.getByRole('button', { name: 'Show less' });
  await expect(collapse).toHaveAttribute('aria-expanded', 'true');
  await expect(patch).toContainText('+ Note 30');
  if (touch) await patch.focus();
  else await collapse.press('Shift+Tab');
  await expect(patch).toBeFocused();
  if (!touch) await expect(patch).toHaveCSS('outline-style', 'solid');
  await patch.press('ArrowDown');
  await expect.poll(() => patch.evaluate(node => node.scrollTop)).toBeGreaterThan(0);
  await patch.press('ArrowUp');
  await expect.poll(() => patch.evaluate(node => node.scrollTop)).toBe(0);
}

for (const touch of [false, true]) {
  const viewport = touch ? { width: 390, height: 844 } : { width: 1280, height: 800 };
  test.describe(`DS-10: Code approval at ${String(viewport.width)}px`, () => {
    test.use({ viewport, hasTouch: touch });
    for (const theme of ['dark', 'light']) {
      test(`inspect a patch, cancel the menu and decline in ${theme}`, async ({ context, page }, info) => {
        await install(context);
        await page.addInitScript(choice => localStorage.setItem('anima.theme', choice), theme);
        await page.emulateMedia({ reducedMotion: theme === 'light' ? 'reduce' : 'no-preference' });
        await open(page, touch);
        const group = page.getByRole('group', { name: 'File change approval' });
        await expect(group).toContainText('Update notes.txt');
        await expect(group).toContainText('/work/release');
        await inspectPatch(group, touch);
        await page.screenshot({ path: info.outputPath('expanded.png'), animations: 'disabled' });
        await activate(group.getByRole('button', { name: 'Show less' }), touch);
        await expect(group.getByRole('button', { name: 'Show more' })).toHaveAttribute('aria-expanded', 'false');
        const more = group.getByRole('button', { name: 'More approval options' });
        await activate(more, touch);
        const menu = page.getByRole('menu', { name: 'More approval options' });
        await expect(menu).toBeInViewport({ ratio: 1 });
        const cancel = menu.getByRole('menuitem', { name: 'Cancel' });
        await expect(cancel).toBeFocused();
        if (touch) await expectTouchTarget(cancel);
        await page.screenshot({ path: info.outputPath('options.png'), animations: 'disabled' });
        await page.keyboard.press('Escape');
        await expect(menu).toBeHidden();
        await expect(more).toBeFocused();
        const decisions = () => page.evaluate(() => Reflect.get(window, 'approvalDecisions'));
        expect(await decisions()).toEqual([]);
        const decline = group.getByRole('button', { name: 'Decline' });
        await expect(decline).toBeInViewport({ ratio: 1 });
        const approve = group.getByRole('button', { name: 'Approve', exact: true });
        await expect(approve).toBeEnabled();
        if (touch) await expectTouchTarget(approve);
        await activate(decline, touch);
        await expect.poll(decisions).toEqual([{ call: 'answer', thread, request, answer: { answer: 'deny', message: 'The person declined this.' } }]);
        await page.evaluate(detail => window.dispatchEvent(new CustomEvent('gallery-runner-update', { detail })),
          { thread, seq: 3, change: 'closed', request, why: 'declined' });
        await expect(group).toHaveCount(0);
        if (!touch) await expect(page.getByRole('region', { name: 'Conversation', exact: true })).toBeFocused();
      });
    }
  });
}
