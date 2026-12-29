import { expect, test, type Locator, type Page } from '@playwright/test';
import { installDesktopShell } from '../../gallery/threads/desktop-shell';
import { EVERY_STATE, IDS } from '../../gallery/threads/scenario';
import { HUB_ORIGIN } from '../../synthetic/access';
import { installSyntheticHub } from '../../synthetic/synthetic-hub';

const path = 'src/' + 'releasesettings'.repeat(7) + 'editor.ts';
const patch = '@@ -1 +1 @@\n-old draft\n+new draft\n';
const proof = 'a'.repeat(86);
const file = { path, kind: 'modified', additions: 1, deletions: 1, patch, binary: false };
const text = 'Keep this check before submitting.';
const message = 'Please look at this change.';

type Fixture = typeof file;

function mockReview({ thread, file, proof }: { thread: string; file: Fixture; proof: string }): void {
  interface Review { kind: string; id: string; text?: string; handled?: boolean }
  interface Args { action?: { call: string; thread: string; review: Review; scope: { scope: string } } }
  interface Note { id: string; original_line: number; text?: string; round: number | null; state: string | null; handled: boolean; line: number | null }
  const shell = Reflect.get(window, '__TAURI_INTERNALS__') as { invoke: (name: string, args?: Args) => Promise<unknown> };
  const invoke = shell.invoke;
  const actions: Review[] = [];
  Reflect.set(window, '__reviewActions', actions);
  let comments: Note[] = [];
  shell.invoke = (name, args) => {
    const action = args?.action;
    if (name !== 'agent_runner_call' || action?.thread !== thread) return invoke(name, args);
    if (action.call === 'workspace_changes') return Promise.resolve({ outcome: 'workspace_changes', result: {
      result: 'ready', turns: [1], commentable: true, comments,
      viewed: [{ path: file.path, proof, state: 'unviewed' }],
      changes: { files: [file], additions: 1, deletions: 1, truncated: false },
    } });
    if (action.call !== 'workspace_review') return invoke(name, args);
    const review = action.review;
    actions.push(review);
    return new Promise(resolve => {
      window.addEventListener('release-review', () => {
        if (review.kind === 'add') comments = [{ ...review, line: 1, original_line: 1, handled: false, state: null, round: null }];
        if (review.kind === 'send') {
          if (actions.filter(item => item.kind === 'send').length === 1) {
            resolve({ outcome: 'refused', why: { refusal: 'program_does_not_answer' } });
            return;
          }
          comments = comments.map(item => ({ ...item, line: null, state: 'uncertain', round: 1 }));
        }
        if (review.kind === 'set_handled') comments = comments.map(item => ({ ...item, handled: review.handled === true }));
        resolve({ outcome: 'ok' });
      }, { once: true });
    });
  };
}

async function openReview(page: Page, theme: string): Promise<Locator> {
  const workspace = { kind: 'worktree', top: '/Users/you/anima', branch: 'code/gates-limits' };
  const running = EVERY_STATE.running.map(row => row['id'] === IDS.talked ? { ...row, preview_files: true, workspace } : row);
  await installDesktopShell(page.context(), { ...EVERY_STATE, running });
  await (await installSyntheticHub(page.context())).signIn();
  await page.addInitScript(choice => localStorage.setItem('anima.theme', choice), theme);
  await page.emulateMedia({ reducedMotion: theme === 'light' ? 'reduce' : 'no-preference' });
  await page.goto(`${HUB_ORIGIN}/code`);
  const toggle = page.getByRole('button', { name: /^Toggle the thread list/u });
  if (await toggle.getAttribute('aria-pressed') === 'false') await toggle.click();
  await page.getByRole('button', { name: /Why does the gates run stop at limits/u }).first().click({ position: { x: 24, y: 12 } });
  await page.evaluate(mockReview, { thread: IDS.talked, file, proof });
  await page.getByRole('button', { name: 'Add to message', exact: true }).press('Enter');
  await page.getByRole('dialog', { name: 'Add to message' }).getByRole('button', { name: 'Diff hunk' }).press('Enter');
  const panel = page.getByRole('region', { name: 'Changes', exact: true });
  await panel.getByRole('combobox', { name: 'Show changes of' }).selectOption('thread');
  await panel.getByRole('button', { name: /^src/u }).press('Enter');
  await panel.getByRole('button', { name: 'Comment on new line 1 of ' + path }).press('Enter');
  return panel.getByRole('region', { name: 'Review comments' });
}

async function release(page: Page): Promise<void> {
  await page.evaluate(() => window.dispatchEvent(new Event('release-review')));
}

async function add(review: Locator, revisitLine = false): Promise<void> {
  const editor = review.getByRole('textbox', { name: 'Line comment' });
  const save = review.getByRole('button', { name: 'Add comment' });
  await expect(editor).toBeFocused();
  await expect(save).toBeDisabled();
  await editor.fill(text);
  await review.page().screenshot({ path: test.info().outputPath('line.png'), animations: 'disabled' });
  expect(await review.evaluate(node => node.scrollWidth <= node.clientWidth)).toBe(true);
  await save.press('Enter');
  await expect(save).toBeDisabled();
  await expect(editor).not.toBeEditable();
  await expect(review).toHaveAttribute('aria-busy', 'true');
  await expect(review.getByRole('button', { name: 'Cancel' })).toBeDisabled();
  // A reader can still focus and copy the submitted line while the runner saves it.
  if (revisitLine) {
    await editor.focus();
    await expect(editor).toBeFocused();
  }
  await release(review.page());
  await expect(review.getByText(text, { exact: true })).toBeVisible();
  await expect(review.getByRole('button', { name: 'Remove draft' })).toBeEnabled();
}

async function retry(review: Locator): Promise<void> {
  const page = review.page();
  const editor = review.getByRole('textbox', { name: 'Message with the review' });
  const send = review.getByRole('button', { name: 'Send review' });
  await expect(editor).toBeFocused();
  await editor.fill(message);
  await send.press('Enter');
  await expect(send).toBeDisabled();
  await expect(editor).not.toBeEditable();
  await expect(review).toHaveAttribute('aria-busy', 'true');
  await expect(send).toBeFocused();
  await page.keyboard.press('Enter');
  await release(page);
  await expect(page.getByRole('region', { name: 'Changes', exact: true }).getByRole('alert')).toBeVisible();
  await expect(editor).toHaveValue(message);
  await expect(send).toBeEnabled();
  await expect(send).toBeFocused();
  await expect(send).toBeInViewport({ ratio: 1 });
  await page.screenshot({ path: test.info().outputPath('retry.png'), animations: 'disabled' });
  await send.press('Enter');
  await expect(send).toBeDisabled();
  await release(page);
  await expect(review.getByText('Round 1 · May have been sent')).toBeVisible();
  await expect(review.getByText('Outdated')).toBeVisible();
  await expect(review.getByText('Use Refresh diff for delivery updates.')).toBeVisible();
  await expect(send).toHaveCount(0);
  await review.getByRole('button', { name: 'Mark handled' }).press('Enter');
  await expect(review).toHaveAttribute('aria-busy', 'true');
  await release(page);
  await expect(review.getByRole('button', { name: 'Reopen comment' })).toBeVisible();
  await page.screenshot({ path: test.info().outputPath('handled.png'), animations: 'disabled' });
}

for (const width of [1280, 900]) {
  test.describe(`Desktop Code review at ${String(width)}px`, () => {
    test.use({ viewport: { width, height: width === 900 ? 600 : 800 } });
    for (const theme of ['dark', 'light']) {
      test(`preserve anchored drafts through refusal and uncertain delivery in ${theme}`, async ({ page }) => {
        const review = await openReview(page, theme);
        await add(review);
        await retry(review);
        const actions = await page.evaluate(() => Reflect.get(window, '__reviewActions') as { id: string }[]);
        const scope = { scope: 'thread' };
        const id = actions[0]?.id;
        const send = { kind: 'send', id: actions[1]?.id, scope, message, notes: [id] };
        expect(actions).toEqual([
          { kind: 'add', id, scope, path, proof, patch, side: 'new', line: 1, text },
          send, send, { kind: 'set_handled', id, handled: true },
        ]);
      });
    }
  });
}

test('move focus from a closing read-only line editor to the review message', async ({ page }) => {
  const review = await openReview(page, 'dark');
  await add(review, true);
  await expect(review.getByRole('textbox', { name: 'Message with the review' })).toBeFocused();
});

for (const collapsed of [false, true]) {
  test(`cancel a line comment and return to the ${collapsed ? 'collapsed file' : 'original line'} by keyboard`, async ({ page }, info) => {
    await page.setViewportSize({ width: 900, height: 600 });
    const review = await openReview(page, collapsed ? 'light' : 'dark');
    const panel = page.getByRole('region', { name: 'Changes', exact: true });
    const fileButton = panel.getByRole('button', { name: /^src/u });
    const line = panel.getByRole('button', { name: 'Comment on new line 1 of ' + path });
    const editor = review.getByRole('textbox', { name: 'Line comment' });
    await expect(editor).toBeFocused();
    await editor.fill(text);
    if (collapsed) {
      await fileButton.press('Enter');
      await expect(line).toBeHidden();
      await expect(fileButton).toBeFocused();
    }
    await editor.focus();
    const tab = info.project.name === 'webkit' && process.platform === 'darwin' ? 'Alt+Tab' : 'Tab';
    await page.keyboard.press(tab);
    await expect(review.getByRole('button', { name: 'Add comment' })).toBeFocused();
    await page.keyboard.press(tab);
    await expect(review.getByRole('button', { name: 'Cancel' })).toBeFocused();
    await page.keyboard.press('Enter');
    await expect(review).toBeHidden();
    const target = collapsed ? fileButton : line;
    await expect(target).toBeFocused();
    await expect(target).toBeInViewport({ ratio: 1 });
    await page.screenshot({ path: info.outputPath('cancelled.png'), scale: 'css', animations: 'disabled' });
    if (collapsed) {
      await page.keyboard.press('Enter');
      await expect(fileButton).toBeFocused();
      await expect(line).toBeVisible();
    }
    await line.press('Enter');
    await expect(editor).toBeFocused();
    await expect(editor).toHaveValue('');
    expect(await page.evaluate(() => Reflect.get(window, '__reviewActions') as unknown[])).toEqual([]);
  });
}
