import type { Locator, Page } from '@playwright/test';
import { expect, test } from '../../../test-hub';
import { installCodeAnswers } from '../../../gallery/code-phone/answers';
import { installDesktopShell } from '../../../gallery/threads/desktop-shell';
import { EVERY_STATE } from '../../../gallery/threads/scenario';

async function target(control: Locator) {
  await expect(control).toBeInViewport({ ratio: 1 });
  expect(await control.evaluate(node => {
    const { x, y, width, height } = node.getBoundingClientRect();
    return width >= 44 && height >= 44 && [2, height / 2, height - 2].every(offset =>
      node.contains(document.elementFromPoint(x + width / 2, y + offset)),
    );
  })).toBe(true);
}

async function capturePhone(page: Page, width: number, file: string) {
  await page.screenshot({ path: test.info().outputPath(file), animations: 'disabled', scale: 'css' });
  await expect(page.locator('html[data-titlebar], [role="group"][aria-label="Window"]')).toHaveCount(0);
  await expect(page.getByRole('button', { name: /^(Minimise|Maximise|Restore|Close) window$/ })).toHaveCount(0);
  expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBeLessThanOrEqual(width);
}

async function protectDraft(page: Page, width: number, size: string, theme: string) {
  const context = page.context();
  await installDesktopShell(context, EVERY_STATE);
  await installCodeAnswers(context);
  await context.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
  await page.goto('/code?new');
  const button = (name: string) => page.getByRole('button', { name, exact: true });
  await button('Choose project').tap();
  await page.getByRole('button', { name: /srv\/work\/anima/ }).tap();
  await page.getByLabel('Requested access').selectOption('ask');
  await button('Done').tap();
  const prompt = page.getByLabel('First prompt');
  const draft = width === 320 ? 'Keep my prompt' : '';
  if (draft) await prompt.fill(draft);
  else {
    await button('Add attachment').tap();
    await page.locator('input[type=file]:not([accept])').setInputFiles({ name: 'note.txt', mimeType: 'text/plain', buffer: Buffer.from('Notes') });
    await expect(button('Remove note.txt')).toBeVisible();
  }
  await page.evaluate(value => { document.documentElement.style.fontSize = value; }, size);
  const start = button('New thread');
  if (draft) await start.press('Enter');
  else await start.tap();
  const dialog = page.getByRole('dialog', { name: 'Discard draft?' });
  await expect(dialog).toBeVisible();
  await expect(button('Cancel')).toBeFocused();
  await expect(dialog).toHaveCSS('opacity', '1');
  await dialog.evaluate(async node => {
    await Promise.all(node.getAnimations().map(animation => animation.finished));
    await new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)));
  });
  for (const name of ['Cancel', 'Discard draft']) {
    const action = button(name);
    await target(action);
    expect(await action.evaluate(node => {
      const range = document.createRange();
      range.selectNodeContents(node);
      // Firefox includes a zero-area rectangle for the trailing Svelte marker.
      const text = [...range.getClientRects()].filter(rect => rect.width > 0 && rect.height > 0);
      return new Set(text.map(rect => Math.round(rect.top))).size;
    })).toBe(1);
  }
  await capturePhone(page, width, 'discard.png');
  if (draft) await page.keyboard.press('Escape');
  else await button('Cancel').tap();
  await expect(dialog).toHaveCount(0);
  await expect(prompt).toHaveValue(draft);
  if (!draft) await expect(button('Remove note.txt')).toBeVisible();
  await start.tap();
  await button('Discard draft').tap();
  await expect(dialog).toHaveCount(0);
  await expect(prompt).toHaveValue('');
  await expect(button('Remove note.txt')).toHaveCount(0);
  await expect(button('Choose project')).toBeEnabled();
}

for (const [width, height, size, theme, userAgent] of [
  [320, 700, '200%', 'dark', 'Mozilla/5.0 (Linux; Android 16; Pixel 9) AppleWebKit/537.36 Mobile Safari/537.36'],
  [390, 844, '100%', 'light', 'Mozilla/5.0 (iPhone; CPU iPhone OS 18_0 like Mac OS X) AppleWebKit/605.1.15 Mobile/15E148'],
] as const) {
  test.describe('Thread navigation at ' + String(width) + 'px and ' + size, () => {
    test.use({ signedIn: true, hasTouch: true, viewport: { width, height }, userAgent });
    test('DS-14: protect unsent work when starting another thread', async ({ page, watch }) => {
      await protectDraft(page, width, size, theme);
      expect(watch.pageErrors).toEqual([]);
    });
  });
}

function swipe(workspace: Locator, start: number, drop: number) {
  return workspace.evaluate((el, [x, y]) => {
    // WebKit does not expose a Touch constructor. Supply the touch lists used by the recogniser.
    function dispatch(name: string, touches: object[], changedTouches: object[]) {
      const event = new Event(name, { bubbles: true });
      Object.assign(event, { touches, changedTouches });
      el.dispatchEvent(event);
    }
    const first = { clientX: x, clientY: 60, identifier: 7 };
    dispatch('touchstart', [first], [first]);
    dispatch('touchend', [], [{ clientX: 160, clientY: y, identifier: 7 }]);
  }, [start, drop]);
}

test.describe('Project return', () => {
  test.use({
    hasTouch: true, signedIn: true, reducedMotion: 'reduce',
    userAgent: 'Mozilla/5.0 (iPhone; CPU iPhone OS 18_0 like Mac OS X) AppleWebKit/605.1.15 Mobile/15E148',
  });
  for (const from of ['composer', 'inbox']) {
    test('DS-14: project edge swipe follows Back to Code from the ' + from, async ({ page, context, watch }, info) => {
      await page.setViewportSize({ width: from === 'composer' ? 390 : 320, height: 844 });
      await installDesktopShell(context, EVERY_STATE);
      await installCodeAnswers(context);
      await page.goto(from === 'composer' ? '/code?new' : '/code');
      const workspace = page.getByRole('group', { name: 'Code workspace' });
      const project = workspace.getByRole('button', { name: 'New project', exact: true });
      await project.tap();
      const back = workspace.getByRole('button', { name: 'Back to Code' });
      const name = workspace.getByLabel('Project name', { exact: true });
      const prompt = workspace.getByLabel('First prompt');
      await expect(back).toBeVisible();
      await name.fill('Clock');
      await prompt.fill('Build a timer');
      await swipe(workspace, 4, 62);
      await expect(page).toHaveURL(/\/code$/);
      await expect(page.getByRole('dialog', { name: 'History' })).toHaveCount(0);
      await project.tap();
      await expect(name).toHaveValue('Clock');
      await expect(prompt).toHaveValue('Build a timer');
      await page.screenshot({ path: info.outputPath('reopened.png'), animations: 'disabled', scale: 'css' });
      await back.tap();
      await expect(page).toHaveURL(/\/code$/);
      await expect(project).toBeVisible();
      expect(watch.pageErrors).toEqual([]);
    });
  }
});
