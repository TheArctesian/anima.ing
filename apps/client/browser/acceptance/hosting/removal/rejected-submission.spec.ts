import type { Locator, Page } from '@playwright/test';
import { onOperations } from '../../../gallery/steps';
import { expect, test } from '../../../test-hub';
import { readings } from '../fixtures/readings';

test.use({ signedIn: true, reducedMotion: 'reduce' });

const applicationId = '0190a000-0000-7000-8002-0000000000a1';
const rejection = 'Anima did not install this application';

async function rejectSubmission(page: Page) {
  await readings(page, 'current');
  const containers = ['web', 'db'].map((name, index) => ({
    id: (index ? 'b' : 'a').repeat(64), name: 'mosaic-' + name,
    managedApplicationId: applicationId, image: 'example.invalid/web:1',
  }));
  const requests: unknown[] = [];
  const reads: unknown[] = [];
  await onOperations(page, ['HostingRemovalMembers'], route => route.fulfill({ json: { data: { containers } } }));
  await onOperations(page, ['HostingRemovalRoutes'], route => route.fulfill({ json: { data: { applicationRoutes: [] } } }));
  await onOperations(page, ['HostingQueueRemoval'], route => {
    requests.push((route.request().postDataJSON() as { variables: unknown }).variables);
    const errors = [{ message: rejection, extensions: { code: 'CONFLICT' }, path: ['queueApplicationRemove'] }];
    return route.fulfill({ json: { data: null, errors } });
  });
  await onOperations(page, ['HostingRemovalStatus'], route => {
    reads.push(route.request().postDataJSON());
    return route.fulfill({ json: { data: { applicationRemove: null } } });
  });
  return { requests, reads };
}

async function captureSettled(dialog: Locator, path: string) {
  await dialog.evaluate(async node => {
    const frame = () => new Promise<void>(resolve => requestAnimationFrame(() => resolve()));
    await frame();
    await Promise.allSettled(node.getAnimations().map(animation => animation.finished));
    // Let WebKit paint the opaque surface after the reduced-motion fade.
    await frame();
    await frame();
  });
  await expect(dialog).toHaveCSS('opacity', '1');
  await dialog.page().screenshot({ path, scale: 'css' });
}

async function submitByKeyboard(cancel: Locator, submit: Locator) {
  const { keyboard } = submit.page();
  await keyboard.press('Tab');
  await expect(cancel).toBeFocused();
  await keyboard.press('Tab');
  await expect(submit).toBeFocused();
  await expect(submit).toHaveCSS('outline-style', 'solid');
  await keyboard.press('Enter');
}

async function focusReopenedName(name: Locator) {
  await name.page().keyboard.press('Shift+Tab');
  await expect(name).toBeFocused();
  await expect(name).toHaveCSS('outline-style', 'solid');
  await expect(name).toBeInViewport({ ratio: 1 });
  await expect.poll(() => name.evaluate(node => node.closest('[data-more-below]') === null)).toBe(true);
}

for (const [width, theme] of [[390, 'dark'], [1280, 'light']] as const) {
  test.describe('Removal rejection at ' + String(width) + 'px', () => {
    test.use({ viewport: { width, height: 844 }, hasTouch: width === 390 });

    test('H88: explicit queue rejection retains choices until Cancel and never polls a receipt', async ({ page, watch }, info) => {
      const fixture = await rejectSubmission(page);
      await page.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
      await page.goto('/hosting');
      await page.getByRole('button', { name: 'mosaic on atlas', exact: true }).press('Enter');
      const details = page.getByRole('table', { name: 'Details for mosaic on atlas' });
      const opener = details.getByRole('button', { name: 'Remove mosaic' });
      await opener.press('Enter');
      const dialog = page.getByRole('dialog', { name: 'Remove mosaic' });
      const impact = 'None returned for this application and machine.';
      await expect(dialog).toContainText(impact);
      const volumes = dialog.getByRole('checkbox', { name: /Also delete/ });
      const images = dialog.getByRole('checkbox', { name: /Also remove/ });
      const name = dialog.getByRole('textbox');
      const submit = dialog.getByRole('button', { name: 'Remove mosaic' });
      await volumes.press('Space');
      await images.press('Space');
      await name.fill('mosaic');
      const cancel = dialog.getByRole('button', { name: 'Cancel' });
      await submitByKeyboard(cancel, submit);

      const alert = dialog.getByRole('alert');
      await expect(alert).toHaveText(rejection);
      await expect(volumes).toBeChecked();
      await expect(images).toBeChecked();
      await expect(name).toHaveValue('mosaic');
      await expect(submit).toBeEnabled();
      await expect(dialog.getByRole('status')).toHaveCount(0);
      await expect(dialog.getByRole('button', { name: 'Check again' })).toHaveCount(0);
      await expect(alert).toBeInViewport({ ratio: 1 });
      await expect.poll(() => alert.evaluate(node => node.closest('[data-more-below]') === null)).toBe(true);
      await expect(name).toBeInViewport({ ratio: 1 });
      await captureSettled(dialog, info.outputPath('rejected.png'));

      await expect(submit).toBeFocused();
      await expect(submit).toHaveCSS('outline-style', 'solid');
      await page.keyboard.press('Shift+Tab');
      await expect(cancel).toBeFocused();
      await page.keyboard.press('Enter');
      await expect(dialog).toHaveCount(0);
      await expect(opener).toBeFocused();
      await page.keyboard.press('Enter');
      await expect(dialog).toContainText(impact);
      await expect(alert).toHaveCount(0);
      await expect(name).toHaveValue('');
      await expect(volumes).not.toBeChecked();
      await expect(images).not.toBeChecked();
      await expect(submit).toBeDisabled();
      await expect(dialog.getByRole('button', { name: 'Cancel' })).toBeFocused();
      await captureSettled(dialog, info.outputPath('reopened.png'));
      await focusReopenedName(name);
      await captureSettled(dialog, info.outputPath('reopened-focus.png'));
      expect(fixture.requests).toEqual([{ input: { applicationId, volumes: true, images: true } }]);
      expect(fixture.reads).toEqual([]);
      expect(watch.pageErrors).toEqual([]);
    });
  });
}
