import type { Locator, Page } from '@playwright/test';
import { onOperations } from '../../../gallery/steps';
import { expect, test } from '../../../test-hub';

test.use({ signedIn: true, reducedMotion: 'reduce' });

const original = '0190a000-0000-7000-8006-000000000086';
const replacement = '0190a000-0000-7000-8006-000000000087';
const unavailable = 'Repository list unavailable.';

async function fixture(page: Page) {
  const reads: (string | null)[] = [];
  const queues: unknown[] = [];
  await onOperations(page, ['HostingApplyTargets'], route => route.fulfill({
    json: { data: { applicationApplyTargets: [{ id: '0190a000-0000-7000-8002-000000000086', name: 'atlas' }] } },
  }));
  await onOperations(page, ['HostingSourceRepositories'], route => {
    const { variables } = route.request().postDataJSON() as { variables: { after?: string } };
    reads.push(variables.after ?? null);
    if (reads.length === 2) return route.fulfill({
      json: { data: null, errors: [{ message: unavailable, extensions: { code: 'CONFLICT' } }] },
    });
    const first = reads.length === 1;
    const more = reads.length === 3;
    const repo = {
      id: first || more ? original : replacement, fullName: first || more ? 'team/photos' : 'team/archive',
      access: 'READY', gone: more, leftOut: false,
    };
    return route.fulfill({ json: { data: { projects: {
      edges: [{ node: { repositories: [repo] } }],
      pageInfo: { hasNextPage: more, endCursor: more ? 'later' : null },
    } } } });
  });
  await onOperations(page, ['HostingQueueApplyFromRepository'], route => {
    queues.push(route.request().postDataJSON());
    return route.fulfill({ json: { errors: [{ message: 'Unexpected apply', extensions: { code: 'CONFLICT' } }] } });
  });
  return { reads, queues };
}

async function capture(page: Page, anchor: Locator, name: string) {
  await anchor.evaluate(node => node.scrollIntoView({ block: 'center' }));
  await expect(anchor).toBeInViewport({ ratio: 1 });
  await page.screenshot({ path: test.info().outputPath(name + '.png'), animations: 'disabled', scale: 'css' });
}

for (const [width, height] of [[320, 640], [390, 844], [1440, 900]] as const) {
  const touch = width < 768;
  const activate = (button: Locator) => touch ? button.tap() : button.press('Enter');
  test.describe('H86 repository recovery at ' + String(width) + 'px', () => {
    test.use({ viewport: { width, height }, hasTouch: touch });
    test('refuse a vanished repository after a failed read and require a new selection', async ({ page, watch }) => {
      const { reads, queues } = await fixture(page);
      await page.addInitScript(dark => localStorage.setItem('anima.theme', dark ? 'dark' : 'light'), width === 320);
      await page.goto('/hosting');
      await activate(page.getByRole('button', { name: 'Deploy Compose' }));
      const dialog = page.getByRole('dialog', { name: 'Deploy Compose' });
      const source = dialog.getByRole('radio', { name: 'From a repository' });
      const list = dialog.getByRole('combobox', { name: 'Repository', exact: true });
      const branch = dialog.getByRole('textbox', { name: 'Branch or commit' });
      const path = dialog.getByRole('textbox', { name: 'Path', exact: true });
      const queue = dialog.getByRole('button', { name: 'Queue apply' });
      await source.check();
      await expect(list).toHaveValue(original);
      await branch.fill('release');
      await path.fill('deploy/compose.yaml');
      await expect(queue).toBeEnabled();
      await dialog.getByRole('radio', { name: 'Paste a file' }).check();
      await source.check();
      const error = dialog.getByRole('alert').filter({ hasText: unavailable });
      await expect(error).toBeVisible();
      await capture(page, error, 'unavailable');
      await expect(queue).toBeDisabled();
      await expect(dialog.getByRole('region', { name: 'Review repository deployment' })).toHaveCount(0);
      await expect(dialog.getByRole('region', { name: 'Branch observation' })).toHaveCount(0);
      const retry = dialog.getByRole('button', { name: 'Read repositories again' });
      if (touch) expect((await retry.boundingBox())?.height).toBeGreaterThanOrEqual(44);
      await activate(retry);
      const more = dialog.getByRole('button', { name: 'More repositories' });
      await expect(more).toBeVisible();
      if (touch) expect((await more.boundingBox())?.height).toBeGreaterThanOrEqual(44);
      await expect(error).toHaveCount(0);
      await expect(list).toBeFocused();
      await expect(queue).toBeDisabled();
      await activate(more);
      await expect(list.locator('option')).toHaveText(['Choose a repository', 'team/archive']);
      await expect(list).toHaveValue('');
      await expect(list).toBeFocused();
      await expect(queue).toBeDisabled();
      await expect(branch).toHaveValue('release');
      await expect(path).toHaveValue('deploy/compose.yaml');
      await capture(page, list, 'selection');
      await list.selectOption({ label: 'team/archive' });
      await expect(list).toHaveValue(replacement);
      await expect(queue).toBeEnabled();
      const read = dialog.getByRole('button', { name: 'Read branch commit' });
      if (touch) expect((await read.boundingBox())?.height).toBeGreaterThanOrEqual(44);
      const review = dialog.getByRole('region', { name: 'Review repository deployment' });
      await expect(review).toContainText(replacement);
      await expect(review).not.toContainText(original);
      await capture(page, review.getByText(replacement), 'ready');
      expect(reads).toEqual([null, null, null, 'later']);
      expect(queues).toEqual([]);
      expect(watch.pageErrors).toEqual([]);
    });
  });
}
