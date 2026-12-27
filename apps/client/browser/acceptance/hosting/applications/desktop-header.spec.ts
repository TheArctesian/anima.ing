import type { Locator, Page } from '@playwright/test';
import { expect, test } from '../../../test-hub';
import { installSyntheticHub } from '../../../synthetic/synthetic-hub';
import { projectConnection } from '../../../synthetic/graphql/projects';
import { onOperations } from '../../../gallery/steps';
import { installDesktopShell } from '../../../gallery/threads/desktop-shell';
import { EVERY_STATE } from '../../../gallery/threads/scenario';

test.use({
  viewport: { width: 800, height: 900 }, reducedMotion: 'reduce',
  hub: async ({ context }, use) => {
    await installDesktopShell(context, EVERY_STATE);
    const hub = await installSyntheticHub(context, { fixtures: set => ({ ...set, extensionsOn: ['projects'] }) });
    await hub.signIn();
    await use(hub);
  },
});

async function openDesktop(page: Page, path: string, title: string) {
  const theme = title === 'Projects' ? 'light' : 'dark';
  await page.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
  await page.goto(path);
  await expect(page.locator('html')).toHaveAttribute('data-theme', theme);
  const heading = page.getByRole('heading', { name: title, exact: true, level: 1 });
  await expect(heading).toBeVisible();
  await page.evaluate(async () => {
    document.documentElement.style.fontSize = '200%';
    await document.fonts.ready;
  });
  await expect(heading).toBeInViewport({ ratio: 1 });
  const lines = await heading.evaluate(node => {
    const title = node.lastChild;
    if (!title) throw new Error('Missing Hosting title');
    const text = document.createRange();
    text.selectNodeContents(title);
    return text.getClientRects().length;
  });
  expect(lines).toBe(1);
}

async function checkHeader(page: Page, name: string, controls: Locator[]) {
  await page.screenshot({ path: test.info().outputPath(name + '.png'), animations: 'disabled', scale: 'css' });
  const header = page.locator('[data-section] > header');
  expect(await header.evaluate(node => node.scrollWidth - node.clientWidth)).toBeLessThanOrEqual(1);
  for (const control of controls) {
    await expect(control).toBeInViewport({ ratio: 1 });
    expect(await control.evaluate(node => {
      const rect = node.getBoundingClientRect();
      return node.contains(document.elementFromPoint(rect.x + rect.width / 2, rect.y + rect.height / 2));
    })).toBe(true);
  }
}

test('H129: enlarged Applications heading leaves both views and deployment reachable', async ({ page, watch }) => {
  await openDesktop(page, '/hosting', 'Applications');
  const views = page.getByRole('radiogroup', { name: 'List', exact: true });
  const apps = views.getByRole('radio', { name: 'Applications' });
  const containers = views.getByRole('radio', { name: 'Containers' });
  const deploy = page.getByRole('button', { name: 'Deploy Compose' });
  await expect(deploy).toBeVisible();
  await checkHeader(page, 'applications', [apps, containers, deploy]);
  await apps.press('ArrowRight');
  await expect(containers).toBeFocused();
  await expect(containers).toBeChecked();
  await page.keyboard.press('Tab');
  await expect(deploy).toBeFocused();
  await checkHeader(page, 'containers', [apps, containers, deploy]);
  await page.setViewportSize({ width: 1440, height: 900 });
  await page.evaluate(() => document.documentElement.style.removeProperty('font-size'));
  await checkHeader(page, 'wide', [apps, containers, deploy]);
  await expect(deploy).toBeFocused();
  await expect(containers).toBeChecked();
  expect(await views.evaluate(node => {
    const radios = node.querySelectorAll('button');
    return radios[0]?.getBoundingClientRect().top === radios[1]?.getBoundingClientRect().top;
  })).toBe(true);
  expect(watch.pageErrors).toEqual([]);
});

test('H168: enlarged Projects heading keeps keyboard access to all pages of projects', async ({ page, watch }) => {
  const projects = projectConnection({});
  const edges = projects.edges as unknown[];
  const cursors: (string | null)[] = [];
  await onOperations(page, ['Projects'], async route => {
    const { variables } = route.request().postDataJSON() as { variables: { leftOut: boolean; after: string | null } };
    if (variables.leftOut) return route.fallback();
    cursors.push(variables.after);
    const result = variables.after === null
      ? { ...projects, edges: edges.slice(0, 2), pageInfo: { hasNextPage: true, endCursor: '1' } }
      : { ...projects, edges: edges.slice(2) };
    await route.fulfill({ json: { data: { projects: result } } });
  });
  await openDesktop(page, '/hosting/projects', 'Projects');
  await expect(page.getByText('2 projects loaded')).toBeVisible();
  const more = page.getByRole('button', { name: 'More projects' });
  const manage = page.getByRole('link', { name: 'Manage projects' });
  const refresh = page.getByRole('button', { name: 'Refresh projects' });
  await checkHeader(page, 'projects', [more, manage, refresh]);
  await more.press('Enter');
  await expect(page.getByText('5 projects loaded')).toBeVisible();
  await expect(more).toHaveCount(0);
  await expect(manage).toBeFocused();
  await checkHeader(page, 'all-projects', [manage, refresh]);
  await page.keyboard.press('Tab');
  await expect(refresh).toBeFocused();
  expect(cursors).toEqual([null, '1']);
  expect(watch.pageErrors).toEqual([]);
});

test('H129: enlarged Routes heading keeps the domain action visible', async ({ page, watch }) => {
  await openDesktop(page, '/hosting/routes', 'Routes');
  const connect = page.getByRole('link', { name: 'Connect a domain' });
  await expect(connect).toBeVisible();
  await checkHeader(page, 'routes', [connect]);
  await connect.press('Enter');
  await expect(page).toHaveURL(/\/hosting\/routes\/domain$/);
  expect(watch.pageErrors).toEqual([]);
});

test('H129: a narrow Hosting page borrows space from the rail without changing the desktop preference', async ({ page, watch }, info) => {
  await page.goto('/hosting');
  const nav = page.getByRole('navigation', { name: 'Hosting sections' });
  const collapse = nav.getByRole('button', { name: 'Collapse Hosting sidebar' });
  const expand = nav.getByRole('button', { name: 'Expand Hosting sidebar' });
  const models = nav.getByRole('link', { name: 'Models', exact: true });
  const group = nav.getByRole('button', { name: 'Model sections' });
  await expect(collapse).toBeVisible();
  await group.focus();
  await page.evaluate(() => { document.documentElement.style.fontSize = '200%'; });
  await expect(expand).toHaveAttribute('aria-expanded', 'false');
  await expect(models).toBeFocused();
  await expect(nav.getByRole('link', { name: 'Library', exact: true })).toBeVisible();
  await expect(nav.getByRole('link', { name: 'Applications' })).toHaveAttribute('aria-current', 'page');
  await expect.poll(() => page.locator('[data-section="hosting-applications"]').evaluate(node => node.clientWidth)).toBeGreaterThan(400);
  await page.screenshot({ path: info.outputPath('rail.png'), scale: 'css', animations: 'disabled' });
  await expand.press('Enter');
  await expect(collapse).toBeFocused();
  await expect(group).toBeVisible();
  await collapse.press('Space');
  await expect(expand).toBeFocused();
  await page.evaluate(() => { document.documentElement.style.removeProperty('font-size'); });
  await expect(collapse).toBeFocused();
  await collapse.press('Enter');
  await page.setViewportSize({ width: 1440, height: 900 });
  await expect(expand).toBeFocused();
  await page.reload();
  await expect(expand).toBeVisible();
  expect(watch.pageErrors).toEqual([]);
});

test('H129: returning from a temporary rail retains focus and folded model choices', async ({ page, watch }) => {
  await page.goto('/hosting');
  const nav = page.getByRole('navigation', { name: 'Hosting sections' });
  const toggle = nav.getByRole('button', { name: /Hosting sidebar/ });
  const models = nav.getByRole('link', { name: 'Models', exact: true });
  const group = nav.getByRole('button', { name: 'Model sections' });
  const library = nav.getByRole('link', { name: 'Library', exact: true });
  const zoom = async (size: string) => page.evaluate(value => { document.documentElement.style.fontSize = value; }, size);
  await group.press('Enter');
  await expect(group).toHaveAttribute('aria-expanded', 'false');
  await zoom('200%');
  await expect(library).toBeVisible();
  await library.focus();
  await zoom('');
  await expect(models).toBeFocused();
  await expect(group).toHaveAttribute('aria-expanded', 'false');
  await expect(library).toHaveCount(0);

  await toggle.press('Enter');
  await zoom('200%');
  await expect.poll(() => nav.evaluate(node => node.clientWidth)).toBeGreaterThan(80);
  await toggle.press('Space');
  await group.focus();
  await zoom('');
  await expect(group).toHaveCount(0);
  await expect(models).toBeFocused();
  await expect(toggle).toHaveAttribute('aria-expanded', 'false');
  expect(watch.pageErrors).toEqual([]);
});
