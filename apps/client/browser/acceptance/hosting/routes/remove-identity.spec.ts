import type { Locator, Page } from '@playwright/test';
import inventory from '../../../../../../crates/anima-cli/tests/it/containers/routes.json' with { type: 'json' };
import { onOperations } from '../../../gallery/steps';
import { expect, test } from '../../../test-hub';

async function removalFixture(page: Page, mismatch = true, failRead = false) {
  const [web, second] = inventory.routes;
  if (!web || !second) throw new Error('Two synthetic routes are required.');
  // Both rows are in the list Hosts.
  const other = { ...second, kind: 'WEB', port: 3000, redirectTo: null };
  const writes: string[] = [];
  let absent = false;
  let release!: () => void;
  const waiting = new Promise<void>(resolve => { release = resolve; });
  await onOperations(page, ['ApplicationRoutes'], request => {
    if (failRead && writes.length && !absent) {
      return request.fulfill({ json: { errors: [{ message: 'Routes unavailable.', extensions: { code: 'UNAVAILABLE' } }] } });
    }
    return request.fulfill({ json: { data: {
      applicationRoutes: absent ? [other] : [web, other],
      devices: { edges: [{ node: { id: web.deviceId, name: 'atlas' } }] },
    } } });
  });
  await onOperations(page, ['RemoveApplicationRoute'], async request => {
    const { variables } = request.request().postDataJSON() as { variables: { id: string } };
    writes.push(variables.id);
    await waiting;
    return request.fulfill({ json: { data: { removeApplicationRoute: mismatch && writes.length === 1 ? other.id : web.id } } });
  });
  return { web, other, writes, release, remove: () => { absent = true; } };
}

for (const width of [320, 1280]) {
  const phone = width === 320;
  test.describe('Route receipt at ' + String(width), () => {
    test.use({ signedIn: true, reducedMotion: 'reduce', hasTouch: phone, viewport: { width, height: phone ? 640 : 844 } });
    test('H113: reject a different removal ID and verify the requested route on reread', async ({ page, watch }, info) => {
      const { web, other, writes, release, remove } = await removalFixture(page);
      const activate = (target: Locator) => phone ? target.tap() : target.press('Enter');
      const row = (name: string) => page.getByRole('button', { name, exact: true });
      const capture = (name: string) => page.screenshot({ path: info.outputPath(name + '.png'), scale: 'css', animations: 'disabled' });
      await page.addInitScript(theme => localStorage.setItem('anima.theme', theme), phone ? 'dark' : 'light');
      await page.goto('/hosting/routes');
      const opener = page.getByRole('region', { name: 'Remove', exact: true }).getByRole('button', { name: 'Remove route' });
      const modal = page.getByRole('dialog', { name: 'Remove ' + web.name + '?' });
      const confirm = modal.getByRole('button', { name: 'Remove route' });
      const refresh = page.getByRole('button', { name: 'Refresh', exact: true });
      await activate(row(web.name));
      await activate(opener);
      try {
        await activate(confirm);
        await expect(confirm).toHaveAttribute('aria-busy', 'true');
        await confirm.press('Enter');
        await expect.poll(() => writes).toEqual([web.id]);
      } finally {
        release();
      }
      const error = modal.getByRole('alert');
      await expect(error).toContainText('The Hub returned a different route ID.');
      await capture('mismatch');
      if (phone) expect(await confirm.evaluate(el => el.getBoundingClientRect().height)).toBeGreaterThanOrEqual(44);
      await expect(error).toBeInViewport({ ratio: 1 });
      await page.keyboard.press('Escape');
      await expect(opener).toBeFocused();
      if (phone) await page.keyboard.press('Escape');
      await expect(row(web.name)).toBeVisible();
      await expect(row(other.name)).toBeVisible();
      await activate(refresh);
      if (phone) await activate(row(web.name));
      else await expect(row(web.name)).toHaveAttribute('aria-pressed', 'true');
      await activate(opener);
      await activate(confirm);
      const note = page.getByRole('status').filter({ hasText: 'still lists ' + web.name });
      await expect(note).toBeVisible();
      await expect(page.getByRole('dialog')).toHaveCount(0);
      await expect(note).toBeInViewport({ ratio: 1, timeout: 2000 });
      await expect(note).toBeFocused({ timeout: 2000 });
      await capture('pending');
      await activate(row(web.name));
      await expect(opener).toBeDisabled();
      if (phone) await page.keyboard.press('Escape');
      remove();
      await activate(refresh);
      const verified = page.getByRole('status').filter({ hasText: 'Removed the route for ' + web.name + ' (' + web.id + ')' });
      await expect(verified).toBeFocused();
      await expect(verified).toBeInViewport({ ratio: 1 });
      await expect(row(web.name)).toHaveCount(0);
      await expect(row(other.name)).toBeVisible();
      await capture('verified');
      expect(writes).toEqual([web.id, web.id]);
      expect(watch.pageErrors).toEqual([]);
    });
  });
}

test.describe('Delayed removal', () => {
  test.use({ signedIn: true, reducedMotion: 'reduce', viewport: { width: 1280, height: 844 } });

  for (const failRead of [false, true]) for (const destination of ['other route', 'search']) {
    test('H113: keep focus on ' + destination + ' while an earlier removal completes' + (failRead ? ' with a failed read' : ''), async ({ page, watch }, info) => {
      const { web, other, writes, release, remove } = await removalFixture(page, false, failRead);
      const row = (name: string) => page.getByRole('button', { name, exact: true });
      const opener = page.getByRole('region', { name: 'Remove', exact: true }).getByRole('button', { name: 'Remove route' });
      const modal = page.getByRole('dialog', { name: 'Remove ' + web.name + '?' });
      const search = page.getByRole('searchbox', { name: 'Find a route' });
      await page.goto('/hosting/routes');
      await row(web.name).press('Enter');
      await opener.press('Enter');
      try {
        await modal.getByRole('button', { name: 'Remove route' }).press('Enter');
        await expect.poll(() => writes).toEqual([web.id]);
        await page.keyboard.press('Escape');
        await expect(modal).toHaveCount(0);
        await row(other.name).press('Enter');
        await expect(opener).toBeEnabled();
        await row(web.name).press('Enter');
        await expect(opener).toBeDisabled({ timeout: 2000 });
        await row(other.name).press('Enter');
        if (destination === 'search') await search.fill('go.example');
      } finally {
        release();
      }
      if (failRead) {
        await expect(page.getByText(/Showing the last inventory/)).toBeVisible({ timeout: 2500 });
      } else await expect(page.getByRole('status').filter({ hasText: 'still lists ' + web.name })).toBeVisible();
      await page.screenshot({ path: info.outputPath('retained.png'), animations: 'disabled', scale: 'css' });
      await expect(row(other.name)).toHaveAttribute('aria-pressed', 'true');
      await expect(destination === 'search' ? search : row(other.name)).toBeFocused();
      if (destination === 'search') await expect(search).toHaveValue('go.example');
      if (failRead) {
        if (destination === 'other route') {
          await row(web.name).press('Enter');
          await expect(opener).toBeDisabled();
          await row(other.name).press('Enter');
        }
        remove();
        await page.getByRole('button', { name: 'Refresh', exact: true }).press('Enter');
        await expect(page.getByText(/Showing the last inventory/)).toHaveCount(0);
        await expect(page.getByRole('status').filter({ hasText: 'Removed the route for ' + web.name })).toBeVisible();
        await expect(row(other.name)).toHaveAttribute('aria-pressed', 'true');
        if (destination === 'search') await expect(search).toHaveValue('go.example');
      }
      expect(writes).toEqual([web.id]);
      expect(watch.pageErrors).toEqual([]);
    });
  }
});
