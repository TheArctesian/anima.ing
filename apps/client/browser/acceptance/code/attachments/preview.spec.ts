import type { Locator, Page } from '@playwright/test';
import { expect, test } from '../../../test-hub';
import { HUB_ORIGIN } from '../../../synthetic/access';
import { installDesktopShell } from '../../../gallery/threads/desktop-shell';
import { ON_TITLE } from '../../../gallery/code-shell/draft';
import { EVERY_STATE } from '../../../gallery/threads/scenario';

const pixel = 'iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR4nGP4n2ryHwAGlwKYRcswpQAAAABJRU5ErkJggg==';
const first = { name: 'first.png', mimeType: 'image/png', buffer: Buffer.from(pixel, 'base64') };
const broken = { ...first, name: 'broken.png', buffer: Buffer.from('bad image') };
const notes = { name: 'notes.txt', mimeType: 'text/plain', buffer: Buffer.from('notes') };

test.use({ signedIn: true });

async function attach(page: Page, files: typeof first[]) {
  await page.getByRole('button', { name: 'Add to message', exact: true }).press('Enter');
  const choosing = page.waitForEvent('filechooser');
  const menu = page.getByRole('dialog', { name: 'Add to message' });
  await menu.getByRole('button', { name: 'Files', exact: true }).press('Enter');
  await (await choosing).setFiles(files);
}

async function uploads(page: Page) {
  await page.evaluate(() => {
    const shell = Reflect.get(window, '__TAURI_INTERNALS__') as {
      invoke: (command: string, args?: { action?: { call: string; size: number } }) => Promise<unknown>;
    };
    const invoke = shell.invoke;
    let index = 0;
    const pending = new Promise<void>(resolve => { Reflect.set(window, '__finishTransfer', resolve); });
    shell.invoke = (command, args) => {
      if (command === 'agent_runner_call' && args?.action?.call === 'attach') {
        const serial = ++index;
        const received = serial <= 2 ? 0 : args.action.size;
        return pending.then(() => ({ outcome: 'attached', id: 'pick-' + String(serial), received }));
      }
      return invoke(command, args);
    };
  });
}

async function checkNotice(page: Page, form: Locator) {
  const add = form.getByRole('button', { name: 'Add to message', exact: true });
  const notice = form.getByRole('alert').filter({ hasText: 'The runner did not take the file whole.' });
  const tip = form.getByRole('tooltip', { name: 'Add to message' });
  await expect(notice).toBeInViewport({ ratio: 1 });
  await expect(add).toBeFocused();
  await expect(tip).toHaveCSS('opacity', '1');
  await expect(tip).toBeInViewport({ ratio: 1 });
  await page.screenshot({ path: test.info().outputPath('focused.png'), animations: 'disabled', scale: 'css' });
  const unobscured = () => notice.evaluate(node => {
    const text = document.createRange();
    text.selectNodeContents(node);
    return [...text.getClientRects()].every(rect => [0.05, 0.5, 0.95].every(at =>
      node.contains(document.elementFromPoint(rect.left + rect.width * at, rect.top + rect.height / 2))));
  });
  expect(await unobscured(), 'Visible refusal with the keyboard on Add').toBe(true);
  const remove = form.getByRole('button', { name: 'Remove notes.txt' });
  await remove.focus();
  await expect(remove).toBeFocused();
  await expect(tip).toHaveCount(0);
  expect(await unobscured(), 'Visible refusal after moving focus to Remove').toBe(true);
}

async function retry(page: Page) {
  const form = page.getByRole('form', { name: 'Composer', exact: true });
  const initial = await form.boundingBox();
  await attach(page, [notes, first]);
  const file = form.getByRole('listitem').filter({ hasText: 'notes.txt' });
  await expect(file).toContainText('0%');
  await expect(form.getByRole('button', { name: 'first.png, still being read' })).toBeDisabled();
  await page.evaluate(() => (Reflect.get(window, '__finishTransfer') as () => void)());
  await expect(file).toContainText('The runner did not take the file whole.');
  await expect(form.getByRole('button', { name: /^first.png: The runner did not take/ })).toBeDisabled();
  await checkNotice(page, form);
  await page.screenshot({ path: test.info().outputPath('failed.png'), animations: 'disabled' });
  const submit = form.getByRole('button', { name: 'Submit message', exact: true });
  await expect(submit).toBeInViewport({ ratio: 1 });
  await expect(submit).toBeDisabled();
  const failed = await form.boundingBox();
  if (!initial || !failed) throw new Error('Missing composer geometry');
  expect(failed.width).toBeLessThanOrEqual(initial.width + 1);
  const reason = file.getByText('The runner did not take the file whole.', { exact: false });
  await expect(reason).toBeInViewport({ ratio: 1 });
  expect(await reason.evaluate(node => node.scrollWidth <= node.clientWidth)).toBe(true);
  await form.getByRole('button', { name: 'Remove notes.txt' }).press('Enter');
  await form.getByRole('button', { name: 'Remove first.png' }).press('Enter');
  await expect(form.getByRole('textbox')).toBeFocused();
}

async function preview(page: Page) {
  const tile = page.getByRole('button', { name: 'Preview first.png' });
  await expect(tile).toHaveAccessibleDescription('File picker');
  await expect.poll(() => tile.locator('img').evaluate(node => (node as HTMLImageElement).naturalWidth)).toBe(1);
  await expect(page.getByRole('button', { name: 'Preview broken.png' }).locator('img')).toHaveCount(0);
  await tile.press('Enter');
  const dialog = page.getByRole('dialog');
  await expect(dialog.getByRole('img', { name: 'first.png' })).toBeVisible();
  await expect(dialog.getByText('1/2')).toBeVisible();
  await page.keyboard.press('ArrowRight');
  await expect(dialog).toHaveAccessibleName('broken.png');
  await expect(dialog.getByText('2/2')).toBeVisible();
  await expect(dialog.getByText(/Image unavailable/)).toBeVisible();
  await page.screenshot({ path: test.info().outputPath('unavailable.png'), animations: 'disabled' });
  await dialog.getByRole('button', { name: 'Previous media' }).press('Enter');
  await expect(dialog).toHaveAccessibleName('first.png');
  await dialog.getByRole('button', { name: 'Next media' }).press('Enter');
  await expect(dialog).toHaveAccessibleName('broken.png');
  await page.keyboard.press('ArrowLeft');
  await expect(dialog).toHaveAccessibleName('first.png');
  await page.keyboard.press('Escape');
  await expect(tile).toBeFocused();
}

for (const width of [1280, 900]) {
  for (const theme of ['dark', 'light'] as const) {
    test(`DS-10: recover from a broken Code preview at ${width}px in ${theme}`, async ({ page, context, watch }, info) => {
      await page.setViewportSize({ width, height: 800 });
      await installDesktopShell(context, EVERY_STATE);
      await page.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
      await page.emulateMedia({ reducedMotion: theme === 'light' ? 'reduce' : 'no-preference' });
      await page.route(url => url.protocol === 'blob:' && url.origin === HUB_ORIGIN, route => route.continue());
      await page.goto('/code');
      const inbox = page.getByRole('complementary', { name: 'Threads of this computer' });
      await inbox.getByRole('button', { name: /Why does the gates run stop at limits/ }).first().click(ON_TITLE);
      // Keep interception enabled between consecutive picker requests.
      page.on('filechooser', () => undefined);
      await uploads(page);
      const form = page.getByRole('form', { name: 'Composer', exact: true });
      const remove = (name: string) => form.getByRole('button', { name: 'Remove ' + name });
      await expect(form.getByRole('listitem')).toHaveCount(0);
      await retry(page);
      await attach(page, [notes]);
      const row = form.getByRole('listitem').filter({ hasText: 'notes.txt' });
      await expect(row).toContainText('File picker');
      await expect(row).toContainText('1 KB');
      await attach(page, [first, broken, { name: 'clip.mp4', mimeType: 'video/mp4', buffer: Buffer.from('fixture') }]);
      await expect(remove('broken.png')).toBeVisible();
      await expect(form.getByRole('button', { name: 'Preview broken.png' })).toBeEnabled();
      const video = form.getByRole('button', { name: 'clip.mp4', exact: true });
      await expect(video).toBeDisabled();
      await video.focus();
      await page.keyboard.press('Enter');
      await expect(page.getByRole('dialog')).toHaveCount(0);
      await expect(row).toBeInViewport({ ratio: 1 });
      await page.screenshot({ path: info.outputPath('mixed.png'), animations: 'disabled' });
      await preview(page);
      await remove('clip.mp4').press('Enter');
      await remove('notes.txt').press('Enter');
      await expect(row).toHaveCount(0);
      await remove('broken.png').press('Enter');
      await form.getByRole('button', { name: 'Preview first.png' }).press('Enter');
      const dialog = page.getByRole('dialog', { name: 'first.png' });
      await expect(dialog).toBeVisible();
      await expect(dialog.getByRole('button', { name: 'Next media' })).toHaveCount(0);
      await dialog.getByRole('button', { name: 'Close', exact: true }).press('Enter');
      await remove('first.png').press('Enter');
      await expect(remove('first.png')).toHaveCount(0);
      await expect(form.getByRole('textbox')).toBeFocused();
      expect(watch.pageErrors).toEqual([]);
    });
  }
}
