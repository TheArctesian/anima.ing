import type { Locator, Page } from '@playwright/test';
import { onOperations } from '../../../gallery/steps';
import { expect, test } from '../../../test-hub';

test.use({ signedIn: true, reducedMotion: 'reduce' });

const deviceId = '0190a000-0000-7000-8002-000000000085';
const applicationId = '0190a000-0000-7000-8006-000000000085';
const broken = 'services:\n  api:\n    image: example.invalid/api:1\n    ports: 80';
const repaired = broken.replace('ports: 80', 'ports: ["8080:80"]');
const environment = 'EXAMPLE=synthetic-marker';
const busy = 'Machine is busy. Review the target and retry.';

async function synthetic(page: Page) {
  const checks: unknown[] = [];
  const queues: unknown[] = [];
  await onOperations(page, ['HostingApplyTargets'], route => route.fulfill({
    json: { data: { applicationApplyTargets: [{ id: deviceId, name: 'atlas' }] } },
  }));
  await onOperations(page, ['HostingCheckCompose'], route => {
    checks.push((route.request().postDataJSON() as { variables: unknown }).variables);
    if (checks.length === 1) return route.fulfill({ json: { errors: [{ message: 'Check unavailable.', extensions: { code: 'CONFLICT' } }] } });
    const syntaxValid = checks.length > 2;
    const problems = syntaxValid ? [] : [{ code: 'WRONG_TYPE', severity: 'ERROR', line: 4, column: 5, serviceNumber: 1, key: 'ports' }];
    return route.fulfill({ json: { data: { composeFileCheck: { syntaxValid, problems, cut: false } } } });
  });
  await onOperations(page, ['HostingQueueApply'], route => {
    queues.push((route.request().postDataJSON() as { variables: unknown }).variables);
    return route.fulfill({ json: { errors: [{ message: busy, extensions: { code: 'CONFLICT' } }] } });
  });
  return { checks, queues };
}

async function touchSize(...controls: Locator[]) {
  for (const control of controls) {
    const bounds = await control.boundingBox();
    expect(bounds?.height).toBeGreaterThanOrEqual(44);
    expect(bounds?.width).toBeGreaterThanOrEqual(44);
  }
}

async function repair(dialog: Locator, phone: boolean) {
  const file = dialog.getByRole('textbox', { name: 'Compose file' });
  const check = dialog.getByRole('button', { name: 'Check syntax' });
  await expect(check).toBeDisabled();
  await file.fill(broken);
  await check.click();
  await expect(dialog.getByRole('alert')).toHaveText('Check unavailable.');
  await expect(file).toHaveValue(broken);
  await check.click();
  const issue = dialog.getByRole('button', { name: /Line 4, column 5/ });
  await expect(dialog.getByRole('button', { name: 'Review deployment' })).toBeDisabled();
  await issue.scrollIntoViewIfNeeded();
  await dialog.page().screenshot({ path: test.info().outputPath('issue.png'), scale: 'css' });
  if (phone) await touchSize(issue, check, dialog.getByRole('radio', { name: 'Compose file' }));
  await issue.press('Enter');
  await expect(file).toBeFocused();
  expect(await file.evaluate((el: HTMLTextAreaElement) => el.selectionStart)).toBe(broken.indexOf('ports'));
  await file.fill(repaired);
  await expect(issue).toHaveCount(0);
  await check.click();
  await expect(dialog.getByText('Syntax passed.')).toBeVisible();
}

for (const width of [320, 390, 1280]) {
  test.describe('Compose at ' + String(width) + 'px', () => {
    const phone = width < 768;
    test.use({ viewport: { width, height: 844 }, hasTouch: phone });
    test('H85 recover validation and refused review, then discard the draft without a second apply', async ({ page }) => {
      const { queues, checks } = await synthetic(page);
      await page.addInitScript(size => localStorage.setItem('anima.theme', size === 390 ? 'light' : 'dark'), width);
      await page.goto('/hosting');
      const open = page.getByRole('button', { name: 'Deploy Compose' });
      const dialog = page.getByRole('dialog', { name: 'Deploy Compose' });
      const review = dialog.getByRole('button', { name: 'Review deployment' });
      const variables = dialog.getByRole('textbox', { name: 'Variables' });
      const pane = dialog.getByRole('radio', { name: 'Environment file' });
      await open.click();
      await repair(dialog, phone);
      expect(checks).toEqual([broken, broken, repaired].map(file => ({ file })));
      await pane.click();
      await variables.fill(environment);
      await dialog.getByText('Update an existing application', { exact: true }).click();
      const id = dialog.getByRole('textbox', { name: 'Application ID' });
      await id.fill('not-an-id');
      await review.click();
      await expect(dialog.getByRole('alert')).toContainText('valid application UUID');
      await id.fill(applicationId);
      await review.click();
      const summary = dialog.getByRole('region', { name: 'Review deployment' });
      await expect(summary.getByRole('heading')).toBeFocused();
      await expect(summary).toContainText(applicationId);
      await expect(summary).toContainText('Attached');
      await expect(dialog).not.toContainText(environment);
      expect(queues).toEqual([]);
      const queue = dialog.getByRole('button', { name: 'Queue apply' });
      if (phone) await touchSize(queue, dialog.getByRole('button', { name: 'Edit draft' }), dialog.getByRole('button', { name: 'Close', exact: true }));
      if (phone) await queue.tap();
      else await queue.press('Enter');
      await expect(dialog.getByRole('alert')).toHaveText(busy);
      await page.screenshot({ path: test.info().outputPath('review.png'), scale: 'css' });
      await dialog.getByRole('button', { name: 'Edit draft' }).click();
      await expect(dialog.getByRole('combobox', { name: 'Target device' })).toBeFocused();
      const file = dialog.getByRole('textbox', { name: 'Compose file' });
      await expect(file).toHaveValue(repaired);
      await expect(id).toHaveValue(applicationId);
      await pane.click();
      await expect(variables).toHaveValue(environment);
      await review.click();
      await dialog.getByRole('button', { name: 'Close', exact: true }).click();
      await expect(dialog).toHaveCount(0);
      await expect(open).toBeFocused();
      await open.click();
      await expect(file).toHaveValue('');
      await dialog.getByText('Update an existing application', { exact: true }).click();
      await expect(id).toHaveValue('');
      await pane.click();
      await expect(variables).toHaveValue('');
      expect(queues).toEqual([{ input: { applicationId, deviceId, composeFile: repaired, environmentFile: environment, keepPrevious: true, pull: true } }]);
    });
  });
}
