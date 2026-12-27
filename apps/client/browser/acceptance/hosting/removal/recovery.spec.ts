import type { Locator, Page } from '@playwright/test';
import { expect, test } from '../../../test-hub';
import { input, machine, removal } from './recovery.fixture';

test.use({ signedIn: true, reducedMotion: 'reduce' });

async function capture(page: Page, dialog: Locator, name: string) {
  const observed = name === 'stale' ? dialog.getByRole('alert') : name === 'confirmation' ? dialog.getByRole('textbox') : null;
  if (observed) {
    await observed.evaluate(node => node.scrollIntoView({ block: 'center' }));
    await expect(observed).toBeInViewport({ ratio: 1 });
  }
  await page.screenshot({ path: test.info().outputPath(name + '.png'), scale: 'css', animations: 'disabled' });
  const clipped = await dialog.evaluate(node => {
    const { left, right } = node.getBoundingClientRect();
    return Array.from(node.querySelectorAll('button, .body, .actions, dl, fieldset, p, label')).filter(child => {
      const box = child.getBoundingClientRect();
      return box.left < left - 1 || box.right > right + 1 || child.scrollWidth > child.clientWidth + 1;
    }).map(child => child.tagName + child.className);
  });
  expect(clipped).toEqual([]);
  for (const button of await dialog.locator('.footer button').all()) {
    await expect(button).toBeInViewport({ ratio: 1 });
    expect(await button.evaluate(node => {
      const { top, bottom, left, right, height } = node.getBoundingClientRect();
      return (innerWidth >= 768 || height >= 44) && [left + 6, right - 6].every(x =>
        [top + 6, bottom - 6].every(y => node.contains(document.elementFromPoint(x, y))));
    })).toBe(true);
  }
}

async function recoverImpact(page: Page, dialog: Locator, activate: (target: Locator) => Promise<void>) {
  const retry = dialog.getByRole('button', { name: 'Read impact again' });
  await retry.evaluate(node => node.scrollIntoView({ block: 'center' }));
  await capture(page, dialog, 'unavailable');
  await activate(retry);
  await expect(dialog.getByText('example.invalid/mosaic:1')).toBeVisible();
  await expect(dialog).not.toContainText('other-web');
  await expect(dialog.getByText('Route references are unavailable.')).toBeVisible();
  await activate(retry);
  await expect(dialog).toContainText('This route list is incomplete.');
  await expect(dialog).toContainText('Mosaic site');
  await expect(dialog).not.toContainText('Other site');
  await activate(retry);
  await expect(dialog).toContainText('None returned for this application and machine.');
}

async function confirmDefaults(dialog: Locator, opener: Locator, activate: (target: Locator) => Promise<void>, requests: unknown[]) {
  const page = dialog.page();
  const volumes = dialog.getByRole('checkbox', { name: /Also delete/ });
  const images = dialog.getByRole('checkbox', { name: /Also remove/ });
  await expect(volumes).not.toBeChecked();
  await expect(images).not.toBeChecked();
  await volumes.check();
  await images.check();
  const submit = dialog.getByRole('button', { name: 'Remove mosaic' });
  const typed = dialog.getByRole('textbox');
  await typed.fill('Mosaic');
  await expect(submit).toBeDisabled();
  await typed.fill('mosaic');
  await expect(submit).toBeEnabled();
  await capture(page, dialog, 'confirmation');
  await activate(dialog.getByRole('button', { name: 'Cancel' }));
  await expect(dialog).toHaveCount(0);
  expect(requests).toEqual([]);
  if (Number(page.viewportSize()?.width) >= 768) await expect(opener).toBeFocused();
  await expect(opener).toBeVisible();
  await activate(opener);
  await expect(dialog).toContainText('None returned for this application and machine.');
  await expect(volumes).not.toBeChecked();
  await expect(images).not.toBeChecked();
  await expect(typed).toHaveValue('');
  await typed.fill('mosaic');
  await activate(submit);
}

for (const [width, theme] of [[320, 'dark'], [390, 'light'], [800, 'light'], [1280, 'dark'], [1280, 'light']] as const) {
  const phone = width < 768;
  const activate = (target: Locator) => phone ? target.tap() : target.press('Enter');
  test.describe('H59 removal at ' + String(width) + ' ' + theme, () => {
    test.use({ viewport: { width, height: 844 }, hasTouch: phone });
    test('recover impact, discard extra selections on cancel and safely reconcile a receipt', async ({ page, watch }) => {
      const fixture = await removal(page);
      await page.addInitScript(settings => {
        localStorage.setItem('anima.theme', settings.theme);
        if (settings.width === 320) localStorage.setItem('anima.typeface.ui', 'opendyslexic');
      }, { width, theme });
      await page.goto(machine);
      const opener = page.getByRole('button', { name: 'Remove mosaic' });
      await expect(opener).toBeVisible();
      await activate(opener);
      const dialog = page.getByRole('dialog', { name: 'Remove mosaic' });
      try {
        await expect(dialog.getByText('Reading observed containers.')).toBeVisible();
        await expect(dialog.getByText('Reading route references.')).toBeVisible();
      } finally {
        fixture.release();
      }
      await expect(dialog.getByRole('alert')).toContainText('could not read the removal impact');
      await page.evaluate(async large => {
        if (large) document.documentElement.style.fontSize = '200%';
        await document.fonts.ready;
      }, width === 320);
      await recoverImpact(page, dialog, activate);
      await confirmDefaults(dialog, opener, activate, fixture.requests);
      await expect(dialog.getByRole('status')).toHaveText('Queued for the machine.');
      await expect(dialog.getByRole('alert')).toContainText('latest state of this receipt is unavailable');
      await expect(dialog.getByRole('status')).toHaveText('Queued for the machine.');
      await capture(page, dialog, 'stale');
      await activate(dialog.getByRole('button', { name: 'Check again' }));
      await expect(dialog.getByRole('status')).toHaveText('Removed 1 container, 1 network.');
      await expect(dialog.getByText('Retention requested')).toBeVisible();
      await capture(page, dialog, 'retained');
      await activate(dialog.getByRole('button', { name: 'Close' }));
      await expect(dialog).toHaveCount(0);
      expect(fixture.requests).toEqual([{ input }]);
      expect(fixture.reads).toEqual([{ id: fixture.receiptId }, { id: fixture.receiptId }]);
      expect(watch.pageErrors).toEqual([]);
    });
  });
}

test('H59: never resubmit a request when the returned receipt changed the volume choice', async ({ page, watch }) => {
  await page.setViewportSize({ width: 1280, height: 900 });
  const fixture = await removal(page, 'mismatch');
  await page.goto(machine);
  const opener = page.getByRole('button', { name: 'Remove mosaic' });
  await opener.press('Enter');
  const dialog = page.getByRole('dialog', { name: 'Remove mosaic' });
  await expect(dialog).toContainText('None returned for this application and machine.');
  await dialog.getByRole('textbox').fill('mosaic');
  await dialog.getByRole('button', { name: 'Remove mosaic' }).press('Enter');
  const alert = dialog.getByRole('alert');
  await expect(alert).toContainText('The returned receipt did not match this removal request.');
  await expect(dialog.getByRole('textbox')).toHaveCount(0);
  await dialog.getByRole('button', { name: 'Close' }).press('Enter');
  await expect(opener).toBeFocused();
  await opener.press('Enter');
  await expect(alert).toContainText('Check application History.');
  await expect(dialog.getByRole('button', { name: 'Remove mosaic' })).toHaveCount(0);
  await capture(page, dialog, 'unverified');
  await page.keyboard.press('Escape');
  await expect(opener).toBeFocused();
  expect(fixture.requests).toEqual([{ input }]);
  expect(fixture.reads).toEqual([]);
  expect(watch.pageErrors).toEqual([]);
});

test('H59: an unmanaged project explains ownership without offering to remove it', async ({ page, watch }) => {
  await page.setViewportSize({ width: 800, height: 760 });
  const fixture = await removal(page, 'unmanaged');
  await page.goto(machine);
  const opener = page.getByRole('button', { name: 'Remove mosaic' });
  await expect(opener).toBeVisible();
  await opener.press('Enter');
  const dialog = page.getByRole('dialog', { name: 'Remove mosaic' });
  await expect(dialog).toContainText('Anima did not install mosaic');
  await expect(dialog.getByRole('textbox')).toHaveCount(0);
  await expect(dialog.getByRole('button')).toHaveCount(1);
  await capture(page, dialog, 'unmanaged');
  await dialog.getByRole('button', { name: 'Close' }).press('Enter');
  await expect(opener).toBeFocused();
  expect(fixture.requests).toEqual([]);
  expect(fixture.impactReads()).toBe(0);
  expect(watch.pageErrors).toEqual([]);
});

test('H59: no matching containers is an unavailable impact, never an observed empty route list', async ({ page, watch }) => {
  await page.setViewportSize({ width: 800, height: 760 });
  const fixture = await removal(page, 'empty');
  await page.goto(machine);
  const opener = page.getByRole('button', { name: 'Remove mosaic' });
  await expect(opener).toBeVisible();
  await opener.press('Enter');
  const dialog = page.getByRole('dialog', { name: 'Remove mosaic' });
  await expect(dialog.getByRole('alert')).toContainText('could not read the removal impact');
  await expect(dialog).toContainText('Exact container membership is unavailable.');
  await expect(dialog).toContainText('Route references are unavailable.');
  await expect(dialog).not.toContainText('None returned for this application and machine.');
  await expect(dialog.getByRole('button', { name: 'Remove mosaic' })).toBeDisabled();
  await capture(page, dialog, 'empty');
  await dialog.getByRole('button', { name: 'Cancel' }).press('Enter');
  await expect(dialog).toHaveCount(0);
  await expect(opener).toBeFocused();
  expect(fixture.requests).toEqual([]);
  expect(watch.pageErrors).toEqual([]);
});

test('H59: a lost removal response stays unverified when the dialog reopens', async ({ page, watch }) => {
  await page.setViewportSize({ width: 1280, height: 900 });
  const fixture = await removal(page, 'lost');
  await page.goto(machine);
  const opener = page.getByRole('button', { name: 'Remove mosaic' }).filter({ hasText: /^Remove$/ });
  await opener.press('Enter');
  const dialog = page.getByRole('dialog', { name: 'Remove mosaic' });
  await expect(dialog).toContainText('None returned for this application and machine.');
  await dialog.getByRole('checkbox', { name: /Also delete/ }).check();
  await dialog.getByRole('checkbox', { name: /Also remove/ }).check();
  await dialog.getByRole('textbox').fill('mosaic');
  const submit = dialog.getByRole('button', { name: 'Remove mosaic' });
  const expected = [{ input: { ...input, volumes: true, images: true } }];
  try {
    await submit.press('Enter');
    await expect.poll(() => fixture.requests).toEqual(expected);
    await page.keyboard.press('Escape');
    await expect(dialog).toBeVisible();
    await expect(opener).not.toBeFocused();
    await page.keyboard.press('Enter');
    await expect(dialog).toBeVisible();
    await expect(dialog.getByRole('button', { name: 'Cancel' })).toBeDisabled();
  } finally {
    fixture.release();
  }
  const alert = dialog.getByRole('alert');
  await expect(alert).toContainText('The Hub did not confirm the request.');
  await dialog.getByRole('button', { name: 'Close' }).press('Enter');
  await expect(opener).toBeFocused();
  await opener.press('Enter');
  await expect(alert).toContainText('Check application History before submitting another removal.');
  await expect(dialog.getByRole('textbox')).toHaveCount(0);
  await expect(submit).toHaveCount(0);
  await capture(page, dialog, 'lost-response');
  await page.keyboard.press('Escape');
  await expect(opener).toBeFocused();
  expect(fixture.requests).toEqual(expected);
  expect(fixture.reads).toEqual([]);
  expect(watch.pageErrors).toEqual([]);
});
