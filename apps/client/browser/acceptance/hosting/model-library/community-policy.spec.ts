import type { Locator, Page } from '@playwright/test';
import { onOperations } from '../../../gallery/steps';
import { expect, test } from '../../../test-hub';
import { name, search } from '../../phone/model-discovery.fixture';

test.use({ signedIn: true, reducedMotion: 'reduce' });

async function policyFixture(page: Page) {
  const scopes: string[] = [];
  const changes: unknown[] = [];
  let release!: () => void;
  const pending = new Promise<void>(resolve => { release = resolve; });
  page.on('request', request => {
    if (!request.postData()?.includes('query HostingModelHubSearch')) return;
    scopes.push((request.postDataJSON() as { variables: { scope: string } }).variables.scope);
  });
  await onOperations(page, ['HostingSetModelHubCommunity'], async route => {
    changes.push((route.request().postDataJSON() as { variables: unknown }).variables);
    if (changes.length === 1) {
      await pending;
      await route.fulfill({ json: { errors: [{ message: 'Policy change refused.', extensions: { code: 'FORBIDDEN' } }] } });
    } else {
      await route.fulfill({ json: { data: { setModelHubCommunitySearch: false } } });
    }
  });
  return { scopes, changes, release };
}

async function checkHeading(policy: Locator) {
  const heading = policy.getByRole('heading', { name: 'Community search policy' });
  expect(await heading.evaluate(node => {
    const word = document.createRange();
    if (!node.firstChild) throw new Error('Missing policy heading');
    word.setStart(node.firstChild, 0);
    word.setEnd(node.firstChild, 'Community'.length);
    return word.getClientRects().length;
  })).toBe(1);
  expect(await policy.evaluate(node => node.scrollWidth <= node.clientWidth)).toBe(true);
}

async function unobstructed(control: Locator) {
  await expect.poll(() => control.evaluate(node => {
    const rect = node.getBoundingClientRect();
    return rect.left >= 0 && rect.right <= innerWidth && [rect.top + 2, rect.bottom - 2].every(y =>
      node.contains(document.elementFromPoint(rect.left + rect.width / 2, y)));
  })).toBe(true);
}

function searchFocus(scale: number, tap: boolean) {
  test('approved results preserve focus and typing in the search field', async ({ page, watch, hub }, info) => {
    await search(page, scale);
    const toggle = page.getByRole('switch', { name: 'Community search policy' });
    const field = page.getByRole('searchbox');
    const models = page.getByRole('region', { name: 'Models on Hugging Face' });
    await expect(models.getByText('2 repositories', { exact: true })).toBeVisible();
    const scope = page.getByRole('combobox', { name: 'Search scope' });
    const repository = page.getByText(name, { exact: true });
    let release!: () => void;
    const pending = new Promise<void>(resolve => { release = resolve; });
    const scopes: string[] = [];
    await onOperations(page, ['HostingSetModelHubCommunity'], route =>
      route.fulfill({ json: { data: { setModelHubCommunitySearch: false } } }));
    await onOperations(page, ['HostingModelHubSearch'], async route => {
      scopes.push((route.request().postDataJSON() as { variables: { scope: string } }).variables.scope);
      await pending;
      await route.fallback();
    });
    try {
      await toggle.press('Space');
      await expect.poll(() => scopes).toEqual(['APPROVED']);
      await expect(toggle).toBeFocused();
      await expect(scope).toHaveValue('APPROVED');
      await expect(repository).toBeVisible();
      if (tap) await field.tap();
      else await field.click();
      await page.keyboard.type('next');
      await expect(field).toBeFocused();
      await unobstructed(field);
    } finally {
      release();
    }
    await expect(repository).toHaveCount(0);
    await expect(page.getByRole('listitem').filter({ hasText: 'example/demo' })).toHaveCount(1);
    await expect(toggle).not.toBeChecked();
    await expect(field).toBeFocused();
    await expect(field).toHaveValue('next');
    await expect(models.getByText('1 repository', { exact: true })).toBeVisible();
    await unobstructed(field);
    await page.screenshot({ path: info.outputPath('search-focus.png'), scale: 'css' });
    expect(scopes).toEqual(['APPROVED']);
    expect(hub.recording.foreignRequests).toBe(0);
    expect(watch.pageErrors).toEqual([]);
  });
}

for (const [width, height, scale] of [[320, 844, 200], [1280, 844, 100], [320, 640, 200], [390, 844, 150]] as const) {
  const tap = height === 640 || width === 390;
  test.describe('Community policy at ' + String(width) + 'px' + (tap ? ' by touch' : ''), () => {
    test.use({ hasTouch: width !== 1280, viewport: { width, height } });
    test('a refused change keeps community results and a keyboard retry restores approved publishers', async ({ page, watch, hub }, info) => {
      const { scopes, changes, release } = await policyFixture(page);
      await search(page, scale);
      const policy = page.getByRole('region', { name: 'Community search policy' });
      const toggle = policy.getByRole('switch');
      const error = policy.getByRole('alert');
      const scope = page.getByRole('combobox', { name: 'Search scope' });
      const repository = page.getByText(name, { exact: true });
      const capture = (file: string) => page.screenshot({ path: info.outputPath(file + '.png'), scale: 'css' });
      await toggle.evaluate(node => node.scrollIntoView({ block: 'center' }));
      await expect(toggle).toBeChecked();
      await expect(toggle).toHaveAccessibleDescription(/Search words are sent to Hugging Face/);
      try {
        if (tap) await toggle.tap();
        else await toggle.press('Space');
        await expect(toggle).toBeDisabled();
        await expect(toggle).toBeChecked();
        await expect(toggle).toBeFocused();
        await page.keyboard.press('Space');
        await expect.poll(() => changes).toEqual([{ on: false }]);
        await capture('pending');
      } finally {
        release();
      }
      await expect(error).toHaveText('Policy change refused.');
      await expect(toggle).toBeFocused();
      await expect(toggle).toBeEnabled();
      await expect(toggle).toBeChecked();
      await expect(scope).toHaveValue('COMMUNITY');
      await expect(repository).toBeVisible();
      expect(scopes).toEqual(['APPROVED', 'COMMUNITY']);
      await capture('refused');
      await unobstructed(error);
      await unobstructed(toggle);
      await checkHeading(policy);
      await page.keyboard.press('Space');
      await expect(toggle).not.toBeChecked();
      await expect(scope).toHaveValue('APPROVED');
      await expect(scope.locator('option[value="COMMUNITY"]')).toHaveCount(0);
      await expect(repository).toHaveCount(0);
      await expect(page.getByRole('listitem').filter({ hasText: 'example/demo' })).toHaveCount(1);
      await expect(error).toHaveCount(0);
      await expect(toggle).toBeFocused();
      await unobstructed(toggle);
      await expect.poll(() => toggle.evaluate(node => {
        const style = getComputedStyle(node);
        const ring = Number.parseFloat(style.outlineWidth) + Number.parseFloat(style.outlineOffset);
        const rect = node.getBoundingClientRect();
        return rect.top >= ring && rect.bottom + ring <= innerHeight;
      })).toBe(true);
      await capture('approved-only');
      expect(scopes).toEqual(['APPROVED', 'COMMUNITY', 'APPROVED']);
      expect(changes).toEqual([{ on: false }, { on: false }]);
      expect(hub.recording.foreignRequests).toBe(0);
      expect(watch.pageErrors).toEqual([]);
    });

    searchFocus(scale, tap);
  });
}
