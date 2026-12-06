import { expect, test, type Locator, type Page } from '@playwright/test';

export const PARENT = '0190a000-0000-7000-8000-000000000071';
export const CHILD = '0190a000-0000-7000-8000-000000000072';
export const SOURCE_PATH = 'timings.ts';
export const SOURCE_LINE = '  const fastPath = true;';
export const PATCH = '@@ -1 +1 @@ timing\n-const limit = 215;\n+const limit = 144;\n';

export async function addWorkspaceEvidence(page: Page, child: Locator, cards: Locator): Promise<void> {
  const plus = child.getByRole('button', { name: 'Add to message', exact: true });
  const picker = page.getByRole('region', { name: 'Workspace context for Side Chat' });
  await plus.press('Enter');
  await child.getByRole('dialog', { name: 'Add to message' }).getByRole('button', { name: 'File lines', exact: true }).press('Enter');
  await expect(picker).toBeFocused();
  await picker.getByRole('button', { name: SOURCE_PATH, exact: true }).press('Enter');
  await picker.getByText('Add file lines to draft', { exact: true }).click();
  await picker.getByRole('spinbutton', { name: 'First line' }).fill('2');
  await picker.getByRole('spinbutton', { name: 'Last line' }).fill('2');
  await picker.getByRole('button', { name: 'Add lines' }).press('Enter');
  await expect(cards.getByText('timings.ts:2', { exact: true })).toBeAttached();
  await page.screenshot({ path: test.info().outputPath('side-workspace-context.png') });
  await picker.getByRole('button', { name: 'Done' }).press('Enter');
  await expect(plus).toBeFocused();
  await plus.press('Enter');
  await child.getByRole('dialog', { name: 'Add to message' }).getByRole('button', { name: 'Diff hunk', exact: true }).press('Enter');
  await picker.getByRole('combobox', { name: 'Show changes of' }).selectOption('uncommitted');
  await picker.locator('button[aria-expanded]').filter({ hasText: SOURCE_PATH }).first().press('Enter');
  await picker.getByRole('button', { name: 'Add hunk to draft', exact: true }).press('Enter');
  await expect(cards.getByText('Diff hunk · timings.ts', { exact: true })).toBeAttached();
  await picker.getByRole('button', { name: 'Done' }).press('Enter');
  await plus.press('Enter');
  await child.getByRole('dialog', { name: 'Add to message' }).getByRole('button', { name: 'Terminal excerpt', exact: true }).press('Enter');
  await expect(page.getByRole('group', { name: 'Terminal context' })).toBeFocused();
  const terminal = page.getByRole('region', { name: 'Worktree terminal' });
  await expect(terminal.getByRole('button', { name: 'Open terminal', exact: true })).toBeVisible();
  await page.getByRole('button', { name: 'Toggle terminal drawer' }).press('Enter');
}

export async function quoteChildReply(page: Page, main: Locator, child: Locator, parentDraft: Locator): Promise<void> {
  const sideReply = 'The fast path merits a focused regression test.';
  await page.evaluate(({ thread, text }) => {
    const receive = (seq: number, update: Record<string, unknown>): void => {
      window.dispatchEvent(new CustomEvent('gallery-runner-update', { detail: { thread, seq, ...update } }));
    };
    receive(201, { change: 'prompt', source: 'person', text: 'Check the fast path.' });
    receive(202, { change: 'said', event: { kind: 'message', text, parent: null } });
    receive(203, { change: 'said', event: { kind: 'turn_ended', outcome: 'completed', source_turn: 'fixture-child-turn' } });
  }, { thread: CHILD, text: sideReply });
  await child.getByRole('button', { name: 'Add reply to parent draft', exact: true }).press('Enter');
  await expect(child.getByRole('region', { name: 'Reply preview' })).toContainText(sideReply);
  await child.getByRole('button', { name: 'Add to parent draft', exact: true }).press('Enter');
  const parentCards = main.getByRole('list', { name: 'Draft context' });
  await parentCards.getByText('Quoted reply · Side comparison', { exact: true }).press('Enter');
  await expect(parentCards.locator('pre')).toHaveText(sideReply);
  await expect(parentDraft).toHaveText('Unsent parent draft');
}

export async function sendChildEvidence(page: Page, childDraft: Locator) {
  const calls = () => page.evaluate(() => Reflect.get(window, '__replyAttachmentCalls') as {
    call: string; thread: string; parent?: string; attachments?: string[]; text?: string;
  }[]);
  expect((await calls()).map((call) => [call.call, call.parent ?? call.thread])).toEqual([['side_chat', PARENT], ['attach', CHILD]]);
  await childDraft.press('Enter');
  await expect.poll(async () => (await calls()).map((call) => [call.call, call.parent ?? call.thread]))
    .toEqual([['side_chat', PARENT], ['attach', CHILD], ['send', CHILD]]);
  const sent = (await calls()).at(-1);
  expect(sent?.attachments).toEqual(['fixture-crop']);
  expect(sent?.text).toMatch(/^Unsent child draft/);
  expect(sent?.text).toContain('"value": 215');
  expect(sent?.text).toContain(SOURCE_LINE);
  expect(sent?.text).toContain('+const limit = 144;');
  expect(sent?.text).not.toMatch(/Unsent parent draft|data:image\/png/);
  return calls;
}

export async function verifyDeviceCoexistence(page: Page, main: Locator, parentDraft: Locator, childDraft: Locator): Promise<void> {
  const deviceToggle = page.getByRole('button', { name: 'Toggle test devices', exact: true });
  const device = page.getByRole('region', { name: 'Device workspace', exact: true });
  await childDraft.evaluate((node) => { Reflect.set(window, '__mountedSideDraft', node); });
  await deviceToggle.press('Enter');
  await expect(device).toBeVisible();
  await expect(childDraft).toHaveText('Unsent child draft');
  await expect(parentDraft).toHaveText('Unsent parent draft');
  await childDraft.fill('Child draft with the device open');
  await expect(main.getByText('Parent is still streaming.')).toBeVisible();
  await page.screenshot({ path: test.info().outputPath('device-and-side-chat.png') });
  await deviceToggle.press('Enter');
  await expect(device).toHaveCount(0);
  expect(await childDraft.evaluate((node) => node === Reflect.get(window, '__mountedSideDraft'))).toBe(true);
  await expect(childDraft).toHaveText('Child draft with the device open');
  await childDraft.fill('Unsent child draft');
}
