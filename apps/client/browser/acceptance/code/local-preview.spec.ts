import { expect, test, type Page } from '@playwright/test';
import { HUB_ORIGIN } from '../../synthetic/access';
import { installPreviewRoute, redirectPreviewCalls, OTHER, OWNER, REPLACEMENT, type PreviewProof } from './local-preview.fixture';

async function chooseThread(page: Page, id: string): Promise<void> {
  const inbox = page.locator('aside[aria-label="Threads of this computer"]');
  const thread = inbox.locator(`[data-thread="${id}"] button.main`);
  if (await inbox.getAttribute('inert') !== null) await page.getByRole('button', { name: /Toggle the thread list/ }).press('Enter');
  await expect(thread).toBeVisible();
  await thread.press('Enter');
}

function fork(page: Page, text: string) {
  return page.locator('section.turn').filter({ hasText: text }).getByRole('button', { name: 'Side Chat from this turn' });
}

async function previewFeedbackEndsAboveSideChat(page: Page): Promise<boolean> {
  const preview = await page.getByRole('region', { name: 'Local preview' }).getByRole('status').boundingBox();
  const side = await page.getByRole('region', { name: 'Side Chat pane' }).boundingBox();
  return preview !== null && side !== null && preview.y + preview.height <= side.y + 1;
}

for (const width of [720, 1440]) {
  test(`a reported preview opens by keyboard and a capture stays with its chosen draft at ${String(width)}px`, async ({ context, page }, info) => {
    page.setDefaultTimeout(12_000);
    await page.setViewportSize({ width, height: 900 });
    await installPreviewRoute(context);
    await page.goto(`${HUB_ORIGIN}/code`);
    await chooseThread(page, OWNER);
    await redirectPreviewCalls(page);
    const proof = () => page.evaluate(() => Reflect.get(window, 'previewProof') as Omit<PreviewProof, 'pending'>);
    const original = page.getByRole('textbox', { name: 'Message Local website' });
    await original.fill('Unsent parent draft');
    await page.getByRole('button', { name: 'Toggle terminal drawer' }).press('Enter');
    const terminal = page.getByRole('region', { name: 'Worktree terminal' });
    await terminal.getByRole('button', { name: 'Open terminal', exact: true }).press('Enter');
    await expect(terminal.getByRole('button', { name: 'Close terminal' })).toBeVisible();

    await page.getByRole('button', { name: 'Toggle local preview' }).press('Enter');
    const panel = page.getByRole('region', { name: 'Local preview' });
    const candidate = panel.getByRole('button', { name: 'Open port 4321 in preview' });
    await expect(candidate).toBeVisible();
    await expect(panel.getByText('Reported by terminal')).toBeVisible();
    expect((await proof()).opens).toEqual([]);
    await candidate.press('Enter');
    const address = panel.getByRole('textbox', { name: 'Preview address' });
    await expect(address).toBeFocused();
    await expect.poll(async () => (await proof()).opens).toEqual([{ owner: OWNER, url: 'http://127.0.0.1:4321/' }]);

    const side = page.getByRole('region', { name: 'Side Chat pane' });
    await fork(page, 'First preview').press('Enter');
    const childDraft = side.getByRole('textbox', { name: /^Message/ });
    await childDraft.fill('Unsent first inspection');
    await expect(address).toHaveValue('http://127.0.0.1:4321/');
    expect((await proof()).opens).toHaveLength(1);
    const toSide = panel.getByRole('button', { name: 'Capture to Side Chat draft' });
    await expect(toSide).toBeEnabled();
    await toSide.press('Enter');
    await expect.poll(() => page.evaluate(() => typeof (Reflect.get(window, 'previewProof') as PreviewProof).pending)).toBe('function');
    await fork(page, 'Later preview').press('Enter');
    await expect(side.getByRole('heading', { name: 'Later inspection' })).toBeVisible();
    await childDraft.fill('Unsent later inspection');
    await page.evaluate(() => (Reflect.get(window, 'previewProof') as PreviewProof).pending?.());
    await expect(panel.getByRole('alert')).toHaveText('Side Chat changed. Take a new capture to use that draft.');
    expect((await proof()).drafts).toEqual([]);

    await panel.getByRole('button', { name: 'Capture to Code draft' }).press('Enter');
    await expect(panel.getByRole('status')).toHaveText('Capture added to Code draft.');
    await toSide.press('Enter');
    await expect(panel.getByRole('status')).toHaveText('Capture added to Side Chat draft.');
    await expect.poll(() => previewFeedbackEndsAboveSideChat(page)).toBe(true);
    await expect.poll(async () => (await proof()).drafts).toEqual([
      { call: 'attach', thread: OWNER }, { call: 'attach', thread: REPLACEMENT },
    ]);
    await expect(original).toHaveText('Unsent parent draft');
    await expect(childDraft).toHaveText('Unsent later inspection');
    await page.screenshot({ path: info.outputPath('direct-preview-capture.png') });

    await chooseThread(page, OTHER);
    await page.getByRole('button', { name: 'Toggle local preview' }).press('Enter');
    await expect(panel.getByRole('list', { name: 'Local servers' })).toHaveCount(0);
    await expect(panel.getByRole('textbox', { name: 'Port' })).toHaveValue('');
  });
  test(`opening a terminal link keeps the excerpt targeted at Side Chat at ${String(width)}px`, async ({ context, page }) => {
    await page.setViewportSize({ width, height: 900 });
    await installPreviewRoute(context);
    await page.goto(`${HUB_ORIGIN}/code`);
    await chooseThread(page, OWNER);
    await redirectPreviewCalls(page, 'http://localhost:4321/\r\nOnly this exact output\r\n$ ');
    await fork(page, 'First preview').press('Enter');

    const side = page.getByRole('region', { name: 'Side Chat pane' });
    await side.getByRole('button', { name: 'Add to message', exact: true }).press('Enter');
    await side.getByRole('button', { name: 'Terminal excerpt', exact: true }).press('Enter');
    const terminal = page.getByRole('region', { name: 'Worktree terminal' });
    await terminal.getByRole('button', { name: 'Open terminal', exact: true }).press('Enter');
    const input = terminal.getByRole('textbox', { name: 'Terminal input' });
    await expect(input).toBeFocused();
    await expect.poll(() => page.evaluate(() => (Reflect.get(window, 'previewProof') as PreviewProof).terminalReads)).toBeGreaterThan(1);

    const screen = terminal.locator('.xterm-screen');
    const position = { x: 40, y: 8 };
    await screen.hover({ position });
    await screen.click({ position });
    const dialog = page.getByRole('dialog', { name: 'Open this link?' });
    await expect(dialog.getByText('http://localhost:4321/', { exact: true })).toBeVisible();
    await dialog.getByRole('button', { name: 'Use port in preview' }).press('Enter');
    const port = page.getByRole('region', { name: 'Local preview' }).getByRole('textbox', { name: 'Port' });
    await expect(port).toBeFocused();
    await expect(port).toHaveValue('4321');

    await input.press('Control+Shift+f');
    const find = terminal.getByRole('textbox', { name: 'Find in terminal' });
    await expect(find).toBeFocused();
    const excerpt = 'this exact output';
    // Let the terminal fit the smaller viewport before selecting a match.
    await find.evaluate(() => new Promise<void>((resolve) => {
      requestAnimationFrame(() => requestAnimationFrame(() => resolve()));
    }));
    await find.pressSequentially(excerpt);
    const add = terminal.getByRole('button', { name: 'Add selection to Side Chat draft', exact: true });
    await expect(add).toBeEnabled();
    await add.press('Enter');

    const card = side.getByRole('list', { name: 'Draft context' });
    await card.getByText('Terminal excerpt', { exact: true }).press('Enter');
    await expect(card.locator('pre')).toHaveJSProperty('textContent', excerpt);
    const main = page.getByRole('form', { name: 'Composer' }).filter({ has: page.getByRole('textbox', { name: 'Message Local website' }) });
    await expect(main.getByRole('list', { name: 'Draft context' })).toHaveCount(0);
  });

}
