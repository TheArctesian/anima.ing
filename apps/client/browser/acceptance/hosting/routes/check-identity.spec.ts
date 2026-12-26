import inventory from '../../../../../../crates/anima-cli/tests/it/containers/routes.json' with { type: 'json' };
import { onOperations } from '../../../gallery/steps';
import { expect, test } from '../../../test-hub';

test.use({ signedIn: true, reducedMotion: 'reduce' });

for (const [width, theme] of [[1280, 'dark'], [1440, 'light']] as const) {
  test(`H108: Check now keeps the route after refusal and a different route response at ${width}px ${theme}`, async ({ page, watch }, info) => {
    await page.setViewportSize({ width, height: 900 });
    await page.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
    const [original, other] = inventory.routes;
    if (!original || !other) throw new Error('Two synthetic routes are required.');
    const current = { ...original, name: 'photos.example.test', proof: 'LOST', waitsFor: 'PROOF', failedReads: 3 };
    const recovered = { ...current, proof: 'PROVEN', failedReads: 0, waitsFor: 'MACHINE_CONSENT', machineConsent: false, checkedAt: '2026-12-11T10:16:00Z' };
    const calls: unknown[] = [];
    await onOperations(page, ['ApplicationRoutes'], route => route.fulfill({ json: { data: {
      applicationRoutes: [current], devices: { edges: [{ node: { id: current.deviceId, name: 'atlas' } }] },
    } } }));
    await onOperations(page, ['CheckApplicationRoute'], async route => {
      const body = route.request().postDataJSON() as { variables: unknown };
      calls.push(body.variables);
      if (calls.length === 1) return route.fulfill({ json: {
        errors: [{ message: 'Route check refused.', extensions: { code: 'CONFLICT' } }],
      } });
      const answer = calls.length === 2 ? { ...recovered, id: other.id, name: other.name } : recovered;
      return route.fulfill({ json: { data: { checkApplicationRoute: answer } } });
    });
    await page.goto('/hosting/routes');
    const row = page.getByRole('button').filter({ has: page.getByText(current.name, { exact: true }) });
    await row.press('Enter');
    const check = page.getByRole('button', { name: 'Check now', exact: true });
    const requirements = page.getByRole('region', { name: 'Route requirements' });
    const alert = page.getByRole('alert').filter({ hasText: 'The hub did not check the route' });
    const capture = (name: string) => page.screenshot({ path: info.outputPath(name + '.png'), scale: 'css', animations: 'disabled' });
    await expect(requirements).toContainText('Name lost');
    await check.press('Enter');
    await expect(alert).toContainText('Route check refused.');
    await expect(requirements).toContainText('Name lost');
    await capture('denied');
    await check.press('Enter');
    await expect.poll(() => calls.length).toBe(2);
    await expect(page.getByText('Route check refused.', { exact: true })).toHaveCount(0);
    await capture('mismatch');
    await expect(alert).toContainText('The Hub returned a different route ID.');
    await expect(row).toBeVisible();
    await expect(requirements).toContainText('Name lost');
    await expect(page.getByText(other.name, { exact: true })).toHaveCount(0);
    await check.press('Enter');
    await expect(alert).toHaveCount(0);
    await expect(requirements).toContainText('Proven');
    await expect(requirements.locator('time')).toHaveAttribute('datetime', recovered.checkedAt);
    await expect(check).toBeFocused();
    await capture('recovered');
    expect(calls).toEqual(Array.from({ length: 3 }, () => ({ id: current.id })));
    expect(watch.pageErrors).toEqual([]);
  });
}
