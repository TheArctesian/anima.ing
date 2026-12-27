import type { Page } from '@playwright/test';
import { onOperations } from '../../gallery/steps';
import { expect, test } from '../../test-hub';
import { name, owner, search } from './model-discovery.fixture';

test.use({ signedIn: true, hasTouch: true, reducedMotion: 'reduce', viewport: { width: 390, height: 844 } });

async function holdPolicyRetry(page: Page, outcome: string) {
  let reads = 0;
  let release!: () => void;
  const held = new Promise<void>(resolve => { release = resolve; });
  await onOperations(page, ['HostingModelSourcePolicy'], async route => {
    const attempt = ++reads;
    if (attempt === 2) await held;
    const json = attempt === 1 || outcome === 'refused'
      ? { data: null, errors: [{ message: 'Source policy unavailable.', extensions: { code: 'UNAVAILABLE' } }] }
      : { data: { approvedModelSources: [outcome === 'approved' ? owner : 'example'], modelPublisherApproval: 'BASE_MODEL' } };
    await route.fulfill({ json });
  });
  return { release, reads: () => reads };
}

for (const outcome of ['refused', 'unapproved', 'approved', 'moved'] as const) {
  test('H95: keyboard recovery of a nested source policy check, ' + outcome, async ({ page, hub, watch }, info) => {
    await search(page, 100);
    const { release, reads } = await holdPolicyRetry(page, outcome);
    await page.getByRole('button', { name: new RegExp(owner, 'u') }).press('Enter');
    const trigger = page.getByRole('button', { name: 'Review repository' });
    await trigger.press('Enter');
    const dialog = page.getByRole('dialog', { name: 'Add a repository' });
    await expect(dialog).toHaveCSS('opacity', '1');
    const retry = dialog.getByRole('button', { name: 'Read source policy again' });
    const add = dialog.getByRole('button', { name: 'Add to library' });
    const back = dialog.getByRole('button', { name: 'Back', exact: true });
    await dialog.getByRole('button', { name: 'Review repository' }).press('Enter');
    await expect(dialog.getByRole('heading', { name, exact: true })).toBeFocused();
    await expect(dialog.getByRole('alert')).toHaveText('Source policy unavailable.');
    await expect(add).toBeDisabled();
    await page.keyboard.press('Tab');
    await expect(retry).toBeFocused();
    await page.keyboard.press('Enter');
    try {
      const status = dialog.getByRole('status').filter({ hasText: 'Reading source policy' });
      await expect(status).toBeVisible();
      await expect(add).toBeDisabled();
      await page.screenshot({ path: info.outputPath('pending.png'), scale: 'css', animations: 'disabled' });
      await expect(status).toBeFocused();
      await expect(status).toBeInViewport({ ratio: 0.99 });
      if (outcome === 'moved') {
        await page.keyboard.press('Tab');
        await expect(back).toBeFocused();
      }
    } finally {
      release();
    }
    if (outcome === 'refused') {
      await expect(dialog.getByRole('alert')).toBeFocused();
      await expect(add).toBeDisabled();
      await page.keyboard.press('Tab');
      await expect(retry).toBeFocused();
    } else if (outcome === 'approved') {
      await expect(dialog.locator('p').filter({ hasText: /^Approved source$/ })).toBeFocused();
      await expect(add).toBeEnabled();
    } else {
      const warning = dialog.getByRole('note');
      await expect(warning).toContainText('Unapproved source.');
      await expect(dialog.getByRole('button', { name: 'Add unapproved repository' })).toBeEnabled();
      await expect(outcome === 'moved' ? back : warning).toBeFocused();
    }
    await page.screenshot({ path: info.outputPath('result.png'), scale: 'css', animations: 'disabled' });
    if (outcome === 'approved' || outcome === 'unapproved') await page.keyboard.press('Enter');
    await page.keyboard.press('Escape');
    await expect(dialog).toHaveCount(0);
    await expect(trigger).toBeFocused();
    expect(reads()).toBe(2);
    expect(hub.recording.where({ operation: 'HostingAddLibraryModel' })).toHaveLength(0);
    expect(watch.pageErrors).toEqual([]);
  });
}
