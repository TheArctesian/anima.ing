import type { Locator, Page } from '@playwright/test';
import inventory from '../../../../../../crates/anima-cli/tests/it/containers/routes.json' with { type: 'json' };
import { onOperations } from '../../../gallery/steps';
import { expect, test } from '../../../test-hub';

test.use({ signedIn: true, reducedMotion: 'reduce' });

async function filteredRoutes(page: Page) {
  const [hidden, redirect] = inventory.routes;
  if (!hidden || !redirect) throw new Error('Two synthetic routes are required.');
  const visible = { ...redirect, proof: 'WAITING', waitsFor: 'PROOF' };
  const calls: unknown[] = [];
  let release: (() => void) | undefined;
  const pending = new Promise<void>(resolve => { release = resolve; });
  await onOperations(page, ['ApplicationRoutes'], route => route.fulfill({ json: { data: {
    applicationRoutes: [hidden, visible], devices: { edges: [{ node: { id: hidden.deviceId, name: 'atlas' } }] },
  } } }));
  await onOperations(page, ['CheckApplicationRoute'], async route => {
    const { variables } = route.request().postDataJSON() as { variables: { id: string } };
    calls.push(variables);
    if (calls.length === 1) {
      await pending;
      return route.fulfill({ json: { errors: [{ message: 'Route check refused.', extensions: { code: 'CONFLICT' } }] } });
    }
    const answer = variables.id === hidden.id
      ? { ...hidden, proof: 'PROVEN', failedReads: 0, waitsFor: 'CERTIFICATE' } : redirect;
    return route.fulfill({ json: { data: { checkApplicationRoute: answer } } });
  });
  return { hidden, visible, calls, release: () => release?.() };
}

async function startCheck(page: Page, check: Locator) {
  await page.getByRole('radiogroup', { name: 'Route view' }).getByRole('radio', { name: 'Routes' }).focus();
  await page.keyboard.press('Tab');
  await expect(check).toBeFocused();
  await expect(check).toHaveCSS('outline-style', 'solid');
  await page.keyboard.press('Enter');
}

async function verifyNotice(failure: Locator) {
  await expect(failure).toContainText('Route check refused.');
  await expect(failure).toBeInViewport({ ratio: 1 });
  expect(await failure.evaluate(node => {
    const { left, right, bottom } = node.getBoundingClientRect();
    return node.contains(document.elementFromPoint((left + right) / 2, bottom - 4));
  })).toBe(true);
}

for (const [width, theme] of [[390, 'light'], [1280, 'dark']] as const) {
  test(`H108: Check all reports a hidden refusal and retries without losing the filter at ${width}px`, async ({ page, watch }, info) => {
    await page.setViewportSize({ width, height: 844 });
    await page.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
    const { hidden, visible, calls, release } = await filteredRoutes(page);
    const capture = (name: string) => page.screenshot({ path: info.outputPath(name + '.png'), scale: 'css', animations: 'disabled' });
    await page.goto('/hosting/routes');
    const search = page.getByRole('searchbox', { name: 'Find a route' });
    const row = (name: string) => page.getByRole('button').filter({ has: page.getByText(name, { exact: true }) });
    await expect(row(hidden.name)).toContainText('Name lost');
    await search.fill(visible.name);
    if (width === 390) await page.getByRole('button', { name: /^Filters and view/ }).press('Enter');
    const check = page.getByRole('button', { name: 'Check all', exact: true });
    const failure = page.getByRole('alert').filter({ hasText: hidden.name });
    await expect(row(hidden.name)).toHaveCount(0);
    await expect(row(visible.name)).toContainText('Waits for TXT record');
    await expect(check).toHaveAccessibleDescription('Check all includes hidden routes');
    await startCheck(page, check);
    try {
      await expect(check).toHaveAttribute('aria-busy', 'true');
      await expect(check).toBeDisabled();
      await page.keyboard.press('Enter');
      await capture('pending');
      expect(calls).toEqual([{ id: hidden.id }]);
    } finally {
      release();
    }
    const batch = [{ id: hidden.id }, { id: visible.id }];
    await expect(row(visible.name)).toContainText('Proven');
    await expect(check).toBeEnabled();
    await expect(check).toBeFocused();
    await capture('partial');
    await verifyNotice(failure);
    await expect(check).toHaveCSS('outline-style', 'solid');
    expect(calls).toEqual(batch);
    await expect(search).toHaveValue(visible.name);
    await expect(row(hidden.name)).toHaveCount(0);
    await page.keyboard.press('Enter');
    await expect.poll(() => calls.length).toBe(4);
    await expect(check).toBeEnabled();
    await expect(check).toBeFocused();
    await expect(failure).toHaveCount(0);
    await expect(search).toHaveValue(visible.name);
    await search.clear();
    await expect(row(hidden.name)).toContainText('Proven');
    await expect(row(visible.name)).toContainText('Proven');
    await row(hidden.name).evaluate(node => node.scrollIntoView({ block: 'nearest' }));
    await capture('recovered');
    expect(calls).toEqual([...batch, ...batch]);
    expect(watch.pageErrors).toEqual([]);
  });
}
