import type { Locator, Page } from '@playwright/test';
import { onOperations } from '../../../gallery/steps';
import { expect, test } from '../../../test-hub';

test.use({ signedIn: true, reducedMotion: 'reduce' });

const repo = '0190a000-0000-7000-8006-000000000091';
const sha = 'e35db623db9a0057666435f8cf6adc01956327b9';
const path = 'deploy/production/compose.yaml';

async function open(page: Page, dark: boolean, touch: boolean) {
  await page.addInitScript(value => localStorage.setItem('anima.theme', value), dark ? 'dark' : 'light');
  await page.goto('/hosting');
  await page.getByRole('button', { name: 'Deploy Compose' }).click();
  const dialog = page.getByRole('dialog', { name: 'Deploy Compose' });
  await dialog.getByRole('radio', { name: 'From a repository' }).check();
  if (touch) await page.evaluate(() => { document.documentElement.style.fontSize = '200%'; });
  await page.evaluate(() => document.fonts.ready);
  return dialog;
}

async function capture(page: Page, dialog: Locator, anchor: Locator, name: string) {
  await anchor.evaluate(node => node.scrollIntoView({ block: 'center' }));
  await page.screenshot({ path: test.info().outputPath(name + '.png'), scale: 'css', animations: 'disabled' });
  expect.soft(await dialog.evaluate(node => {
    const body = node.querySelector('.body');
    if (!body) throw new Error('Missing dialog content');
    return Math.max(node.scrollWidth - node.clientWidth, body.scrollWidth - body.clientWidth);
  }), name).toBeLessThanOrEqual(1);
}

const deviceId = '0190a000-0000-7000-8002-000000000091';
const applicationId = '0190a000-0000-7000-8006-000000000086';
const id = '0190a000-0000-7000-8008-000000000086';
const other = '0190a000-0000-7000-8002-000000000099';
const marker = 'EXAMPLE=synthetic-only';

async function submitRepository(page: Page, mismatch: boolean) {
  const writes: unknown[] = [];
  await onOperations(page, ['HostingApplyTargets'], route => route.fulfill({
    json: { data: { applicationApplyTargets: [{ id: deviceId, name: 'atlas' }] } },
  }));
  await onOperations(page, ['HostingSourceRepositories'], route => route.fulfill({
    json: { data: { projects: {
      edges: [{ node: { repositories: [{ id: repo, fullName: 'team/photos', access: 'READY', gone: false, leftOut: false }] } }],
      pageInfo: { hasNextPage: false, endCursor: null },
    } } },
  }));
  await onOperations(page, ['HostingQueueApply'], route => {
    writes.push(route.request().postDataJSON());
    return route.fulfill({ json: { errors: [{ message: 'Unexpected deployment' }] } });
  });
  const submissions: unknown[] = [];
  const polls: unknown[] = [];
  const receipt = { id, deviceId, applicationId, state: 'done', reason: null, health: 'healthy' };
  await onOperations(page, ['HostingQueueApplyFromRepository'], route => {
    submissions.push((route.request().postDataJSON() as { variables: unknown }).variables);
    if (!mismatch && submissions.length === 1) {
      return route.fulfill({ json: { errors: [{ message: 'The device is busy.', extensions: { code: 'CONFLICT' } }] } });
    }
    const answer = mismatch ? { ...receipt, id: 'foreign-receipt', deviceId: other } : receipt;
    return route.fulfill({ json: { data: { queueApplicationApplyFromRepository: answer } } });
  });
  await onOperations(page, ['HostingApplyStatus'], route => {
    polls.push((route.request().postDataJSON() as { variables: unknown }).variables);
    return route.fulfill({ json: { data: { applicationApply: receipt } } });
  });
  const dialog = await open(page, mismatch, mismatch);
  await dialog.getByRole('textbox', { name: 'Branch or commit' }).fill(sha);
  await dialog.getByRole('textbox', { name: 'Path', exact: true }).fill(path);
  await dialog.getByText('Update an existing application', { exact: true }).tap();
  await dialog.getByRole('textbox', { name: 'Application ID' }).fill(applicationId);
  await dialog.getByRole('checkbox', { name: 'Keep the previous version' }).uncheck();
  await dialog.locator('summary').filter({ hasText: 'Environment file' }).tap();
  await dialog.getByRole('textbox', { name: 'Variables' }).fill(marker);
  const queue = dialog.getByRole('button', { name: 'Queue apply' });
  await queue.tap();
  await expect.poll(() => submissions.length).toBe(1);
  expect(writes).toEqual([]);
  return { dialog, submissions, polls, queue };
}

async function checkFirstView(dialog: Locator, name: string) {
  const alert = dialog.getByRole('alert');
  const close = dialog.getByRole('button', { name: 'Close', exact: true });
  const prepare = dialog.getByRole('button', { name: 'Prepare a different apply' });
  await expect(dialog).toHaveCSS('opacity', '1');
  await dialog.page().screenshot({ path: test.info().outputPath(name + '.png'), animations: 'disabled', scale: 'css' });
  for (const target of [alert, close, prepare]) {
    await expect(target).toBeInViewport({ ratio: 1 });
    const bounds = await target.evaluate(el => {
      const box = el.getBoundingClientRect();
      const clear = [box.top + 2, box.bottom - 2].every(y => el.contains(document.elementFromPoint(box.left + box.width / 2, y)));
      return { clear, height: box.height, width: box.width };
    });
    expect(bounds.clear).toBe(true);
    if (target !== alert) {
      expect(bounds.height).toBeGreaterThanOrEqual(44);
      expect(bounds.width).toBeGreaterThanOrEqual(44);
    }
  }
  await prepare.tap({ trial: true });
  await close.tap({ trial: true });
}

for (const width of [320, 390]) {
  test.describe('H86 repository receipt at ' + String(width) + 'px', () => {
    test.use({ viewport: { width, height: 844 }, hasTouch: true });
    test('track only the submitted machine and application after queueing', async ({ page, watch }) => {
      const mismatch = width === 320;
      const { dialog, submissions, queue, polls } = await submitRepository(page, mismatch);
      const alert = dialog.getByRole('alert');
      const receipt = dialog.getByRole('region', { name: 'Deployment receipt' });
      if (mismatch) {
        await expect(alert).toContainText('did not confirm', { timeout: 3000 });
        await expect(receipt).toHaveCount(0);
        await expect(dialog).not.toContainText('foreign-receipt');
        await expect(dialog).not.toContainText(other);
        await expect(dialog).toContainText(deviceId);
        await expect(dialog).toContainText(applicationId);
        await expect(queue).toHaveCount(0);
        await checkFirstView(dialog, 'first');
        await capture(page, dialog, alert, 'unconfirmed');
        await dialog.getByRole('button', { name: 'Close', exact: true }).tap();
        await expect(dialog).toHaveCount(0);
        await page.getByRole('button', { name: 'Deploy Compose' }).tap();
        await expect(alert).toContainText('did not confirm');
        await expect(queue).toHaveCount(0);
        await checkFirstView(dialog, 'reopened');
        expect(polls).toEqual([]);
        await dialog.getByText('Track an apply').tap();
        await dialog.getByRole('textbox', { name: 'Apply ID' }).fill(id);
        await dialog.getByRole('button', { name: 'Check status' }).tap();
      } else {
        await expect(alert).toHaveText('The device is busy.');
        await expect(queue).toBeEnabled();
        await expect(dialog.getByRole('textbox', { name: 'Variables' })).toHaveValue(marker);
        await queue.tap();
      }
      await expect(receipt).toContainText(id);
      await expect(receipt.getByRole('status')).toContainText('healthy');
      await expect(dialog.getByRole('region', { name: 'Earlier images' })).toHaveCount(0);
      await expect(dialog.getByRole('textbox', { name: 'Variables' })).toHaveCount(0);
      await expect(alert).toHaveCount(0);
      await capture(page, dialog, receipt, 'confirmed');
      const input = { repository: repo, deviceId, applicationId, ref: sha, path, keepPrevious: false, pull: true, follow: 'PINNED', environmentFile: marker };
      expect(submissions).toEqual(mismatch ? [{ input }] : [{ input }, { input }]);
      expect(polls).toEqual(mismatch ? [{ id }] : []);
      expect(watch.pageErrors).toEqual([]);
    });
  });
}
