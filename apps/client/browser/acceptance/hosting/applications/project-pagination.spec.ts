import type { Page } from '@playwright/test';
import { expect, test } from '../../../test-hub';
import { installSyntheticHub } from '../../../synthetic/synthetic-hub';
import { projectConnection } from '../../../synthetic/graphql/projects';
import { HUB_ORIGIN } from '../../../synthetic/access';
import { installDesktopShell } from '../../../gallery/threads/desktop-shell';
import { EVERY_STATE } from '../../../gallery/threads/scenario';

test.use({
  reducedMotion: 'reduce',
  hub: async ({ context }, use) => {
    await installDesktopShell(context, EVERY_STATE);
    const hub = await installSyntheticHub(context, { fixtures: set => ({ ...set, extensionsOn: ['projects'] }) });
    await hub.signIn();
    await use(hub);
  },
});

const jobs = ['FAILED', 'RUNNING', 'QUEUED', 'DONE'].map((state, index) => ({
  id: 'build-' + String(index), type: 'build', state, attempt: 2, deviceId: 'workshop',
  build: { recipe: 'source_image_v1', commit: 'fa46e1a'.padEnd(40, String(index)), target: 'linux-x86_64' },
  createdAt: '2026-12-14T05:00:00Z', claimedAt: '2026-12-14T05:01:00Z',
  endedAt: '2026-12-14T05:02:00Z', reason: 'build_failed',
}));

async function capture(page: Page, name: string) {
  await page.evaluate(() => document.fonts.ready);
  await page.screenshot({ path: test.info().outputPath(name + '.png'), animations: 'disabled', scale: 'css' });
}

async function pagedProjects(page: Page, refuse = true) {
  const projects = projectConnection({});
  const edges = projects.edges as { node: { id: string; name: string } }[];
  const reads: string[] = [];
  const cursors: string[] = [];
  let release!: () => void;
  const pending = new Promise<void>(resolve => { release = resolve; });
  await page.route(HUB_ORIGIN + '/graphql', async route => {
    const { query, variables } = route.request().postDataJSON() as {
      query: string; variables: { project: string; leftOut: boolean; after: string | null };
    };
    if (query.includes('query ProjectBuildList')) {
      const name = edges.find(edge => edge.node.id === variables.project)?.node.name;
      if (!name) throw new Error('Unexpected build project');
      reads.push(name);
      return route.fulfill({ json: { data: { jobs: { nodes: [jobs[name === 'homelab' ? 2 : 0]] } } } });
    }
    if (!query.includes('query Projects(') || variables.leftOut) return route.fallback();
    if (variables.after == null) {
      const first = { ...projects, edges: edges.slice(0, 2), pageInfo: { hasNextPage: true, endCursor: '1' } };
      return route.fulfill({ json: { data: { projects: first } } });
    }
    cursors.push(variables.after);
    if (cursors.length === 1) {
      await pending;
      if (refuse) return route.fulfill({ json: { errors: [{ message: 'More projects unavailable.', extensions: { code: 'CONFLICT' } }] } });
    }
    return route.fulfill({ json: { data: { projects: { ...projects, edges: edges.slice(2) } } } });
  });
  return { reads, cursors, release };
}

for (const width of [1280, 800]) {
  test.describe('H168 project pagination at ' + String(width) + 'px', () => {
    test.use({ viewport: { width, height: 900 } });
    test('keep the active build on refusal and recover keyboard selection on retry', async ({ page, watch }) => {
      const theme = width === 800 ? 'light' : 'dark';
      await page.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
      const inventory = await pagedProjects(page);
      await page.goto('/hosting/builds');
      await expect(page.locator('html')).toHaveAttribute('data-theme', theme);
      if (width === 800) await page.evaluate(() => { document.documentElement.style.fontSize = '200%'; });
      const select = page.getByRole('combobox', { name: 'Project', exact: true });
      const revision = page.locator('button.columns code');
      const more = page.getByRole('button', { name: 'More projects', exact: true });
      const refusal = page.getByRole('alert').filter({ hasText: 'More projects unavailable.' });
      await expect(revision).toHaveText(['fa46e1a0']);
      await select.focus();
      await page.keyboard.press('Tab');
      await expect(more).toBeFocused();
      try {
        await page.keyboard.press('Enter');
        await expect.poll(() => inventory.cursors).toEqual(['1']);
        await expect(more).toHaveAttribute('aria-busy', 'true');
        await expect(more).toBeDisabled();
        await expect(page.getByRole('button', { name: 'Refresh projects' })).toBeDisabled();
        await page.keyboard.press('Enter');
        await expect(more).toBeFocused();
      } finally { inventory.release(); }
      await expect(refusal).toBeVisible();
      await expect(more).toBeFocused();
      await expect(select.locator('option')).toHaveText(['anima', 'site']);
      await expect(revision).toHaveText(['fa46e1a0']);
      await capture(page, 'page-refusal');
      const title = page.getByRole('heading', { name: 'Builds', exact: true });
      await expect(title).toBeInViewport({ ratio: 1 });
      expect(await title.evaluate(node => {
        const bounds = node.closest('header')?.getBoundingClientRect();
        return !!bounds && node.getBoundingClientRect().right <= bounds.right + 1 && node.scrollWidth <= node.clientWidth + 1;
      })).toBe(true);
      await page.keyboard.press('Enter');
      await expect(more).toHaveCount(0);
      await expect(refusal).toHaveCount(0);
      await expect(select).toBeFocused();
      await expect(select.locator('option:checked')).toHaveText('anima');
      await expect(select).toBeInViewport();
      await capture(page, 'page-retry');
      await page.keyboard.press('h');
      await expect(revision).toHaveText(['fa46e1a2']);
      expect(inventory.reads).toEqual(['anima', 'homelab']);
      expect(inventory.cursors).toEqual(['1', '1']);
      expect(watch.pageErrors).toEqual([]);
    });
  });
}

test('H168 project pagination keeps focus on Manage projects after tabbing away', async ({ page, watch }) => {
  const inventory = await pagedProjects(page, false);
  await page.goto('/hosting/builds');
  const more = page.getByRole('button', { name: 'More projects', exact: true });
  const manage = page.getByRole('link', { name: 'Manage projects' });
  try {
    await more.press('Enter');
    await expect.poll(() => inventory.cursors).toEqual(['1']);
    await page.keyboard.press(test.info().project.name === 'webkit' && process.platform === 'darwin' ? 'Alt+Tab' : 'Tab');
    await expect(manage).toBeFocused();
  } finally { inventory.release(); }
  await expect(more).toHaveCount(0);
  await expect(manage).toBeFocused();
  await expect(page.getByRole('button', { name: 'Refresh projects' })).toBeEnabled();
  expect(watch.pageErrors).toEqual([]);
});
