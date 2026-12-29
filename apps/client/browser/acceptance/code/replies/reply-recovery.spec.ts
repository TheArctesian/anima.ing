import { expect, test, type Locator, type Page } from '@playwright/test';
import { HUB_ORIGIN } from '../../../synthetic/access';
import { installSyntheticHub } from '../../../synthetic/synthetic-hub';
import { installDesktopShell } from '../../../gallery/threads/desktop-shell';
import { CHILD, PARENT } from '../../../gallery/code-shell/reply-workspace';
import { scenario, select, connectFixture } from '../../../gallery/code-shell/replies/reply-fixture';

const profiles = [[1280, 'dark'], [1280, 'light'], [1440, 'dark'], [960, 'dark']] as const;

async function openReply(page: Page, width: number, theme: string) {
  const context = page.context();
  await page.setViewportSize({ width, height: 900 });
  await page.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
  await installDesktopShell(context, scenario(true));
  await context.addInitScript(() => Reflect.set(window, '__TAURI_EVENT_PLUGIN_INTERNALS__', { unregisterListener: () => undefined }));
  await (await installSyntheticHub(context)).signIn();
  await page.route(new RegExp(`^blob:${HUB_ORIGIN}/`), (route) => route.continue());
  await page.goto(`${HUB_ORIGIN}/code`);
  await select(page, /Source comparison/);
  await connectFixture(page, PARENT, true);

  const main = page.locator('.canvas').first();
  const parentDraft = main.getByRole('textbox', { name: /^Message/ });
  await parentDraft.fill('Unsent parent draft');
  await expect(main.getByText('Parent is still streaming.')).toBeVisible();
  await main.getByRole('button', { name: 'Side Chat from this turn', exact: true }).press('Enter');
  const child = page.getByRole('region', { name: 'Side Chat pane' });
  const childDraft = child.getByRole('textbox', { name: /^Message/ });
  await childDraft.fill('Keep my question');
  const sideReply = 'The fast path merits a focused regression test.';
  await page.evaluate(({ thread, text }) => {
    const receive = (seq: number, update: Record<string, unknown>): void => {
      window.dispatchEvent(new CustomEvent('gallery-runner-update', { detail: { thread, seq, ...update } }));
    };
    receive(201, { change: 'prompt', source: 'person', text: 'Check the fast path.' });
    receive(202, { change: 'said', event: { kind: 'message', text, parent: null } });
    receive(203, { change: 'said', event: { kind: 'turn_ended', outcome: 'completed', source_turn: 'fixture-child-turn' } });
  }, { thread: CHILD, text: sideReply });
  const opener = child.getByRole('button', { name: 'Add reply to parent draft', exact: true });
  const preview = child.getByRole('region', { name: 'Reply preview' });
  const confirm = preview.getByRole('button', { name: 'Add to parent draft' });
  const cards = main.getByRole('list', { name: 'Draft context' });
  const remove = cards.getByRole('button', { name: /Remove Quoted reply/ });
  return { parentDraft, childDraft, sideReply, opener, preview, confirm, remove, child };
}

async function retryQuote(page: Page, width: number, theme: string) {
  const state = await openReply(page, width, theme);
  const { parentDraft, childDraft, sideReply, opener, preview, confirm, remove } = state;
  await opener.press('Enter');
  await expect(preview.locator('pre')).toHaveText(sideReply);
  await preview.getByRole('button', { name: 'Cancel' }).press('Enter');
  await expect(preview).toHaveCount(0);
  await expect(opener).toBeFocused();
  await expect(remove).toHaveCount(0);
  for (let count = 1; count <= 8; count++) {
    await opener.press('Enter');
    await expect(preview.getByRole('heading')).toBeFocused();
    await confirm.press('Enter');
    await expect(remove).toHaveCount(count);
  }
  await opener.press('Enter');
  await confirm.press('Enter');
  await expect(preview.getByRole('alert')).toContainText('could not accept');
  await expect(preview.locator('pre')).toHaveText(sideReply);
  await expect(remove).toHaveCount(8);
  await expect(confirm).toBeFocused();
  await expect(confirm).toBeInViewport({ ratio: 1 });
  await expect(preview.getByRole('alert')).toBeInViewport({ ratio: 1 });
  await page.screenshot({ path: test.info().outputPath('rejected.png') });
  await remove.first().press('Enter');
  await expect(remove).toHaveCount(7);
  await confirm.press('Enter');
  await expect(opener).toBeFocused();
  await expect(remove).toHaveCount(8);
  await expect(parentDraft).toHaveText('Unsent parent draft');
  await expect(childDraft).toHaveText('Keep my question');
  await expect(page.getByText('This excerpt does not fit in the draft.')).toHaveCount(0);
  await expect(page.getByText('The thread runner could not load earlier turns.')).toHaveCount(0);
  await page.screenshot({ path: test.info().outputPath('recovered.png') });
  await expireReply(page, state, 8);
}

test('Side Chat can retry a rejected quote after making room in the parent draft', async ({ page }) => {
  await retryQuote(page, 1280, 'dark');
});

for (const [width, theme] of profiles) {
  const profile = String(width) + 'px ' + theme;
  if (width !== 1280 || theme !== 'dark') {
    test('Retry a full parent draft at ' + profile, async ({ page }) => {
      await retryQuote(page, width, theme);
    });
  }

  test('A staged reply expires at ' + profile, async ({ page }) => {
    await expireReply(page, await openReply(page, width, theme), 0);
  });
}

test('Side Chat moves focus to Cancel when the focused confirmation expires', async ({ page }) => {
  const { parentDraft, childDraft, sideReply, opener, preview, confirm, remove, child } = await openReply(page, 960, 'dark');
  const cancel = preview.getByRole('button', { name: 'Cancel' });
  await openFromKeyboard(page, opener);
  await expect(preview.locator('pre')).toHaveText(sideReply);
  await expect(preview.getByRole('heading')).toBeFocused();
  await expectKeyboardFocus(preview.getByRole('heading'));
  // Tab can scroll a clipped action into view. Check the stacked pane before moving focus.
  await page.screenshot({ path: test.info().outputPath('initial-preview.png') });
  await expectPreviewAction(cancel);
  await expectPreviewAction(confirm);
  await page.keyboard.press('Tab');
  await expect(cancel).toBeFocused();
  await page.keyboard.press('Tab');
  await expect(confirm).toBeEnabled();
  await expect(confirm).toBeFocused();
  await expectFullRing(confirm);
  await page.screenshot({ path: test.info().outputPath('focused-confirm.png') });

  await evictReply(page);
  await expect(preview.getByRole('status')).toHaveText('This reply is no longer available.');
  await expect(preview.locator('pre')).toHaveCount(0);
  await expect(confirm).toBeDisabled();
  await expect(cancel).toBeFocused();
  await expectFullRing(cancel);
  await expect(remove).toHaveCount(0);
  await expect(parentDraft).toHaveText('Unsent parent draft');
  await expect(childDraft).toHaveText('Keep my question');
  await page.screenshot({ path: test.info().outputPath('expired-cancel.png') });

  // Use the keyboard directly so the test cannot move lost focus back to Cancel.
  await page.keyboard.press('Enter');
  await expect(preview).toHaveCount(0);
  await expect(child.getByRole('button', { name: 'Close Side Chat pane' })).toBeFocused();
  await expect(remove).toHaveCount(0);
  await expect(parentDraft).toHaveText('Unsent parent draft');
  await expect(childDraft).toHaveText('Keep my question');
});

async function expectFullRing(control: Locator) {
  await expectKeyboardFocus(control);
  await expect.poll(() => control.evaluate(button => {
    const pane = button.closest('section')?.getBoundingClientRect();
    if (!pane) return false;
    const style = getComputedStyle(button);
    const edge = parseFloat(style.outlineWidth) + parseFloat(style.outlineOffset);
    const rect = button.getBoundingClientRect();
    return rect.top - edge >= pane.top && rect.bottom + edge <= pane.bottom &&
      rect.left - edge >= pane.left && rect.right + edge <= pane.right;
  })).toBe(true);
}

async function expectPreviewAction(control: Locator) {
  await expect(control).toBeEnabled();
  await expect(control).toBeInViewport({ ratio: 1 });
  await expect.poll(() => control.evaluate(button => {
    const { left, top, width, height, bottom } = button.getBoundingClientRect();
    return [top + 2, top + height / 2, bottom - 2].every(y =>
      button.contains(document.elementFromPoint(left + width / 2, y)));
  })).toBe(true);
}

async function evictReply(page: Page) {
  // Keep the child open while new entries move the quoted reply out of live history.
  await page.evaluate(thread => {
    for (let i = 0; i < 2_000; i++) {
      const event = { kind: 'notice', text: 'Operation ' + String(i), parent: null };
      window.dispatchEvent(new CustomEvent('gallery-runner-update', {
        detail: { thread, seq: 204 + i, change: 'said', event },
      }));
    }
  }, CHILD);
}

async function expectKeyboardFocus(control: Locator) {
  await expect(control).toBeInViewport({ ratio: 1 });
  await expect.poll(() => control.evaluate(node => {
    const style = getComputedStyle(node);
    return node.matches(':focus-visible') && style.outlineStyle !== 'none' && parseFloat(style.outlineWidth) > 0;
  })).toBe(true);
}

async function openFromKeyboard(page: Page, opener: Locator) {
  const firefox = page.context().browser()?.browserType().name() === 'firefox';
  if (firefox) {
    // Locator.press can focus the opener without activating Firefox's keyboard focus ring.
    await opener.focus();
    await page.keyboard.press('Tab');
    await page.keyboard.press('Shift+Tab');
    await expect(opener).toBeFocused();
    await page.keyboard.press('Enter');
  } else await opener.press('Enter');
  return firefox;
}

async function expireReply(page: Page, state: Awaited<ReturnType<typeof openReply>>, kept: number) {
  const { parentDraft, childDraft, sideReply, opener, preview, confirm, remove, child } = state;
  const firefox = await openFromKeyboard(page, opener);
  await expect(preview.locator('pre')).toHaveText(sideReply);
  await expect(confirm).toBeEnabled();
  await expect(preview.getByRole('heading')).toBeFocused();
  if (firefox) await expectKeyboardFocus(preview.getByRole('heading'));
  await page.screenshot({ path: test.info().outputPath('current.png') });
  await evictReply(page);
  await expect(preview.getByRole('status')).toHaveText('This reply is no longer available.');
  await expect(preview.locator('pre')).toHaveCount(0);
  await expect(confirm).toBeDisabled();
  await expect(remove).toHaveCount(kept);
  await expect(parentDraft).toHaveText('Unsent parent draft');
  await expect(childDraft).toHaveText('Keep my question');
  await expect(preview.getByRole('heading')).toBeFocused();
  if (firefox) await expectKeyboardFocus(preview.getByRole('heading'));
  await page.screenshot({ path: test.info().outputPath('expired.png') });
  if (firefox) {
    await page.keyboard.press('Tab');
    await expect(preview.getByRole('button', { name: 'Cancel' })).toBeFocused();
  }
  await preview.getByRole('button', { name: 'Cancel' }).press('Enter');
  await expect(preview).toHaveCount(0);
  await expect(child.getByRole('button', { name: 'Close Side Chat pane' })).toBeFocused();
  await expect(parentDraft).toHaveText('Unsent parent draft');
  await expect(childDraft).toHaveText('Keep my question');
  await expect(remove).toHaveCount(kept);
}
