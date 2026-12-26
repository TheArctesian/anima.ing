import { fileURLToPath } from 'node:url';
import { expect, test, type Page } from '@playwright/test';
import { getOperationAST, parse } from 'graphql';
import { HUB_ORIGIN } from '../../../synthetic/access';
import { installSyntheticHub } from '../../../synthetic/synthetic-hub';
import { storedSettings } from '../../shots';
import { installDesktopShell } from '../../threads/desktop-shell';
import { EVERY_STATE } from '../../threads/scenario';

const folder = fileURLToPath(new URL('../../../../gallery-shots/code-shell/h168/', import.meta.url));

async function prepare(page: Page, theme: 'light' | 'dark', width: number): Promise<void> {
  await page.context().addInitScript((settings) => {
    for (const [key, value] of Object.entries(settings)) localStorage.setItem(key, value);
  }, storedSettings({ width, theme, folder: theme, dyslexic: false }));
  await installDesktopShell(page.context(), EVERY_STATE);
  const hub = await installSyntheticHub(page.context(), { fixtures: (set) => ({ ...set, extensionsOn: ['projects'] }) });
  await hub.signIn();
  let projectId: string | undefined;
  await page.route(`${HUB_ORIGIN}/graphql`, async (route) => {
    const body = route.request().postDataJSON() as { query: string; variables: { project?: string } };
    const operation = getOperationAST(parse(body.query))?.name?.value;
    const jobs = ['RUNNING', 'DONE', 'FAILED', 'QUEUED'].map((state, index) => ({
      id: 'build-' + String(index), type: 'build', state, attempt: 1, deviceId: 'workshop',
      build: { recipe: 'source_image_v1', commit: 'fa46e1a'.padEnd(40, String(index)), target: 'linux-x86_64' },
      createdAt: '2026-12-14T05:00:00Z',
    }));
    if (operation === 'ProjectBuildList') {
      projectId = body.variables.project;
      await route.fulfill({ json: { data: { jobs: { nodes: jobs } } } });
    } else if (operation === 'ProjectBuildLog') {
      await route.fulfill({ json: { data: { job: { job: { ...jobs[0], projectId }, log: 'Synthetic build output' } } } });
    } else await route.fallback();
  });
}

async function aligned(page: Page): Promise<void> {
  await expect.poll(() => page.evaluate(() => {
    const app = document.querySelector('#main-nav')?.getBoundingClientRect();
    const hosting = document.querySelector('nav[aria-label="Hosting sections"]')?.getBoundingClientRect();
    return app && hosting ? Math.abs(hosting.left - app.right) : Infinity;
  })).toBeLessThanOrEqual(1);
}

for (const theme of ['dark', 'light'] as const) {
  for (const width of [390, 1440, 2048]) {
    test(`H168 project and attempt inspection ${theme} ${String(width)}`, async ({ page }) => {
      const path = `${folder}${theme}-${String(width)}`;
      await page.setViewportSize({ width, height: 930 });
      await prepare(page, theme, width);
      await page.goto(`${HUB_ORIGIN}/hosting/projects`);
      const rows = page.locator('button.columns');
      await rows.first().click();
      await expect(page.getByText('Recent builds')).toBeVisible();
      if (width === 390) await expect(page.getByRole('dialog')).toHaveCSS('opacity', '1');
      await page.screenshot({ path: path + '-project.png' });
      await page.goto(`${HUB_ORIGIN}/hosting/builds`);
      await rows.first().click();
      await expect(page.getByText('Artifact evidence')).toBeVisible();
      if (width > 1000) {
        // Hosting starts with the main rail folded for this visit, independently of its section list.
        const rail = page.getByRole('navigation', { name: 'Main', exact: true });
        const expand = rail.getByRole('button', { name: 'Expand sidebar', exact: true });
        await expect(expand).toHaveAttribute('aria-expanded', 'false');
        await aligned(page);
        await expand.click();
        await expect(rail.getByRole('button', { name: 'Collapse sidebar', exact: true })).toHaveAttribute('aria-expanded', 'true');
        await aligned(page);
        await page.getByRole('button', { name: 'Collapse Hosting sidebar' }).click();
        await aligned(page);
        await page.getByRole('button', { name: 'Collapse sidebar', exact: true }).click();
        await expect(page.getByRole('button', { name: 'Expand sidebar', exact: true })).toBeVisible();
        await aligned(page);
        await page.getByRole('separator', { name: 'Resize inspector' }).press('ArrowLeft');
        await page.locator('.drawer button').first().click();
        await expect(page.getByText('Synthetic build output')).toBeVisible();
      }
      if (width === 390) await expect(page.getByRole('dialog')).toHaveCSS('opacity', '1');
      await page.screenshot({ path: path + '-attempt.png' });
      await page.getByRole('button', { name: 'Full details', exact: true }).click();
      await expect(page.getByRole('button', { name: 'Back to list' })).toBeVisible();
      await expect(page.getByRole('button', { name: 'Back to list' })).toBeFocused();
      await expect(page.locator('[data-hosting-sheet]')).toHaveCount(0);
      await page.screenshot({ path: path + '-full.png' });
      await expect.poll(() => page.evaluate(() => document.documentElement.scrollWidth)).toBeLessThanOrEqual(width);
    });
  }
}
