import type { Locator, Page } from '@playwright/test';
import { withHub } from '../../../src/lib/hosted/usage/usage.fixture';
import { onOperations } from '../../gallery/steps';
import { HUB_ORIGIN } from '../../synthetic/access';
import { installSyntheticHub } from '../../synthetic/synthetic-hub';
import { expect, test } from '../../test-hub';
import { DEVICE_IDS } from '../screens';

test.use({
  reducedMotion: 'reduce',
  hub: async ({ context }, use) => {
    const hub = await installSyntheticHub(context, {
      fixtures: loaded => ({
        ...loaded,
        devices: loaded.devices.map(row => row.id === DEVICE_IDS.macMini ? { ...row, kind: 'hub' } : row),
      }),
    });
    await hub.signIn();
    await use(hub);
  },
});

async function serveFigures(page: Page) {
  let recovered = false;
  let release!: () => void;
  const waiting = new Promise<void>(resolve => { release = resolve; });
  await page.route(HUB_ORIGIN + '/_door/usage', async route => {
    if (recovered) return route.fulfill({ json: { ...withHub({ id: 'hub' }), owes: true } });
    await waiting;
    return route.fulfill({ status: 401, json: {} });
  });
  await onOperations(page, ['Retention'], route => route.fulfill({ json: { data: { retention: [
    { subject: 'METRICS', days: 30 }, { subject: 'HEARTBEATS', days: 90 },
  ] } } }));
  await onOperations(page, ['HubKeptCounts'], route => {
    const { variables } = route.request().postDataJSON() as { variables: { after: string | null } };
    const last = variables.after === 'next';
    if (last && !recovered) {
      return route.fulfill({ json: { errors: [{ message: 'Read interrupted.', extensions: { code: 'CONFLICT' } }] } });
    }
    const checks = last ? [{ id: 'c' }] : [{ id: 'a' }, { id: 'b' }];
    return route.fulfill({ json: { data: { devices: {
      totalCount: 2, edges: [{ node: { checks } }], pageInfo: { hasNextPage: !last, endCursor: last ? null : 'next' },
    } } } });
  });
  return { release, recover: () => { recovered = true; } };
}

async function capture(card: Locator, name: string) {
  await card.evaluate(node => node.scrollIntoView({ block: 'center', behavior: 'instant' }));
  await expect(card).toBeInViewport();
  expect(await card.evaluate(node => node.scrollWidth <= node.clientWidth + 1)).toBe(true);
  await card.page().screenshot({ path: test.info().outputPath(name + '.png'), animations: 'disabled', scale: 'css' });
}

for (const [width, theme] of [[390, 'dark'], [1280, 'light']] as const) {
  test.describe('Hosted overview at ' + String(width), () => {
    test.use({ hasTouch: width === 390, viewport: { width, height: 844 } });
    test('HMD-073: retain independent hub figures during account and check-count recovery', async ({ page, hub, watch }) => {
      await page.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
      const state = await serveFigures(page);
      const plan = page.getByRole('region', { name: 'Plan and usage', exact: true });
      const kept = page.getByRole('region', { name: 'What the hub keeps', exact: true });
      const counts = kept.locator('dd');
      const history = '30 days of metrics, 90 days of check results';
      try {
        await page.goto('/devices/' + DEVICE_IDS.macMini);
        await expect(plan).toHaveAttribute('aria-busy', 'true');
        await expect(plan).toContainText('Loading…');
        await expect(kept).toHaveAttribute('aria-busy', 'false');
        await expect(counts).toHaveText(['2', 'Not available just now', history]);
        await capture(plan, 'loading-plan');
      } finally {
        state.release();
      }
      await expect(plan).toHaveAttribute('aria-busy', 'false');
      await expect(plan).toContainText('Sign in to your Anima.ing account');
      await expect(plan).toContainText('Data of your hub');
      await expect(plan).not.toContainText('Disk used of the plan');
      await capture(kept, 'partial-counts');
      state.recover();
      await page.reload({ waitUntil: 'domcontentloaded' });
      await expect(counts).toHaveText(['2', '3', history]);
      await expect(plan).toContainText('Data of your hub');
      await expect(plan).toContainText('Disk used of the plan');
      await expect(plan).toContainText('(25%)');
      await expect(plan).toContainText('$4.12');
      const account = plan.getByRole('link', { name: 'Open your account' });
      await expect(account).toHaveAttribute('href', 'https://cloud.anima.ing/account');
      await expect(account).toHaveAttribute('rel', 'noreferrer');
      const tab = test.info().project.name === 'webkit' && process.platform === 'darwin' ? 'Alt+Tab' : 'Tab';
      await account.focus();
      await page.keyboard.press('Shift+' + tab);
      await expect(account).not.toBeFocused();
      await page.keyboard.press(tab);
      await expect(account).toBeFocused();
      expect(await account.evaluate(el => el.matches(':focus-visible'))).toBe(true);
      expect(await account.evaluate(el => parseFloat(getComputedStyle(el).outlineWidth))).toBeGreaterThan(0);
      await capture(plan, 'account-recovered');
      await capture(kept, 'counts-recovered');
      expect(hub.recording.foreignRequests).toBe(0);
      expect(watch.pageErrors).toEqual([]);
    });
  });
}
