import type { Locator, Page } from '@playwright/test';
import { onOperations } from '../../../gallery/steps';
import { installSyntheticHub } from '../../../synthetic/synthetic-hub';
import { expect, test } from '../../../test-hub';

test.use({
  reducedMotion: 'reduce',
  hub: async ({ context }, use) => {
    const hub = await installSyntheticHub(context, { fixtures: loaded => ({ ...loaded, extensionsOn: ['projects'] }) });
    await hub.signIn();
    await use(hub);
  },
});

async function capture(page: Page, name: string) {
  await page.screenshot({ path: test.info().outputPath(name + '.png'), animations: 'disabled', scale: 'css' });
}

async function browse(page: Page, theme: string) {
  await page.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
  const projectGroups = [
    { id: 'web', name: 'Web', projectIds: ['0190f000-0000-7000-8000-000000000001', '0190f000-0000-7000-8000-000000000003'] },
    { id: 'later', name: 'Later', projectIds: [] },
  ];
  await onOperations(page, ['SharedProjectGroups'], route => route.fulfill({ json: { data: { projectGroups } } }));
  await page.goto('/projects');
  const anima = page.getByRole('link', { name: 'anima', exact: true });
  await expect(anima).toBeVisible();
  await page.evaluate(async () => { await document.fonts.ready; });
  const sort = page.getByRole('combobox', { name: 'Sort', exact: true });
  const show = page.getByRole('radiogroup', { name: 'Show by' });
  await sort.selectOption('LAST_COMMIT');
  await expect(show).toHaveCount(0);
  const results = page.getByRole('region', { name: 'All projects', exact: true });
  const site = page.getByRole('link', { name: 'site', exact: true });
  await expect(results.locator(site)).toBeVisible();
  const card = results.locator('.tile').filter({ has: site });
  await expect(card.getByRole('img', { name: /^\d{4}-\d{2}-\d{2} ·/ })).toHaveAccessibleDescription('No commits recorded');
  await expect(card).toContainText('28 days UTC · Today so far');
  await expect(results).not.toContainText('Loading Git activity…');
  await capture(page, 'metadata-order');
  await sort.selectOption('NAME');
  await expect(anima).toBeVisible();
  await show.getByRole('radio', { name: 'Status' }).press('ArrowRight');
  await expect(show.getByRole('radio', { name: 'Group', exact: true })).toBeChecked();
  const desk = page.getByRole('list', { name: 'Groups and projects' });
  await expect(desk.getByRole('link')).toHaveCount(3);
  await expect(desk.getByRole('link', { name: /\banima\b/ })).toHaveAttribute('href', '/projects/anima');
  await expect(desk.getByRole('button', { name: 'Later, 0 projects' })).toBeVisible();
  await capture(page, 'desk');
}

async function cancelDraft(trigger: Locator, original: string, tab: string) {
  const page = trigger.page();
  await trigger.press('Enter');
  const dialog = page.getByRole('dialog', { name: original ? 'Rename group' : 'New group' });
  const name = dialog.getByRole('textbox', { name: 'Name', exact: true });
  await expect(name).toBeFocused();
  await expect(name).toHaveValue(original);
  await name.fill('Discard this group');
  await page.keyboard.press(tab);
  const cancel = dialog.getByRole('button', { name: 'Cancel' });
  await expect(cancel).toBeFocused();
  await expect(cancel).toBeInViewport({ ratio: 1 });
  await expect(dialog).toHaveCSS('opacity', '1');
  await capture(page, original ? 'rename-draft' : 'new-draft');
  await page.keyboard.press('Enter');
  await expect(dialog).toBeHidden();
  await expect(trigger).toBeFocused();
}

async function selectProjects(page: Page, tab: string) {
  const select = page.getByRole('button', { name: 'Select', exact: true });
  await select.press('Enter');
  const bar = page.getByRole('toolbar', { name: 'Selected projects' });
  const create = bar.getByRole('button', { name: 'New group' });
  await expect(create).toBeDisabled();
  const web = page.getByRole('region', { name: 'Web', exact: true });
  const head = web.getByRole('button', { name: /^Web/ });
  await head.press('Space');
  await expect(head).toHaveAttribute('aria-expanded', 'false');
  await expect(web.getByRole('checkbox')).toHaveCount(0);
  await head.press('Space');
  await expect(web.getByRole('checkbox')).toHaveCount(2);
  const search = page.getByRole('searchbox', { name: 'Find a project' });
  await search.fill('example/site');
  const boxes = page.getByRole('checkbox', { name: /^Select / });
  await expect(boxes).toHaveCount(1);
  await bar.getByRole('button', { name: 'Select all' }).press('Enter');
  const site = web.getByRole('checkbox', { name: 'Select site' });
  await expect(site).toBeChecked();
  await expect(bar).toContainText('1 selected');
  await search.fill('');
  await expect(boxes).toHaveCount(5);
  const blog = web.getByRole('checkbox', { name: 'Select blog' });
  await blog.press('Space');
  await expect(bar).toContainText('2 selected');
  await expect(bar.getByRole('combobox')).toBeEnabled();
  await cancelDraft(create, '', tab);
  await expect(blog).toBeChecked();
  await expect(site).toBeChecked();
  await expect(bar).toContainText('2 selected');
  await capture(page, 'selection-preserved');
  await bar.getByRole('button', { name: 'Done' }).press('Enter');
  await expect(bar).toBeHidden();
  await expect(page.getByRole('button', { name: /^Discard this group/ })).toHaveCount(0);
  await select.press('Enter');
  await expect(bar).toContainText('0 selected');
  await expect(create).toBeDisabled();
  await bar.getByRole('button', { name: 'Done' }).press('Enter');
}

async function openFolder(page: Page, tab: string) {
  const folder = page.getByRole('button', { name: 'Web, 2 projects' });
  await folder.press('Enter');
  const panel = page.getByRole('region', { name: 'Web', exact: true });
  await expect(panel).toBeFocused();
  await expect(page.locator('ul[aria-label="Groups and projects"]')).toHaveJSProperty('inert', true);
  await expect(panel.getByRole('link')).toHaveCount(2);
  await expect(panel.getByRole('link', { name: /\bblog\b/ })).toHaveAttribute('href', '/projects/blog');
  await expect(panel.getByRole('link', { name: /\bsite\b/ })).toHaveAttribute('href', '/projects/site');
  await page.keyboard.press(tab);
  await expect(panel.getByRole('button', { name: /^Web/ })).toBeFocused();
  await page.keyboard.press(tab);
  const rename = panel.getByRole('button', { name: 'Rename', exact: true });
  await expect(rename).toBeFocused();
  await expect(rename).toHaveCSS('outline-style', 'solid');
  await capture(page, 'open-folder');
  await cancelDraft(rename, 'Web', tab);
  await expect(panel.getByRole('link')).toHaveCount(2);
  await page.keyboard.press('Escape');
  await expect(panel).toBeHidden();
  await expect(folder).toHaveAttribute('aria-expanded', 'false');
  await expect(folder).toBeFocused();
  await capture(page, 'folder-return');
}

for (const [width, height, theme] of [[1440, 960, 'light'], [1024, 900, 'dark']] as const) {
  test.describe('Project desk ' + String(width), () => {
    test.use({ viewport: { width, height }, colorScheme: theme });
    test('PRO-072: browse grouped projects and cancel creation and rename', async ({ page, hub, watch, browserName }) => {
      const tab = process.platform === 'darwin' && browserName === 'webkit' ? 'Alt+Tab' : 'Tab';
      await browse(page, theme);
      const requests = hub.recording.where({ operation: 'Projects' }).map(request => request.variables);
      expect(requests).toContainEqual(expect.objectContaining({ browse: expect.objectContaining({ order: 'LAST_COMMIT' }) }));
      await selectProjects(page, tab);
      await openFolder(page, tab);
      for (const operation of ['CreateSharedProjectGroup', 'RenameSharedProjectGroup', 'DeleteSharedProjectGroup', 'MoveSharedProjects', 'ImportDeviceProjectGroup']) {
        expect(hub.recording.where({ operation })).toHaveLength(0);
      }
      expect(hub.recording.foreignRequests).toBe(0);
      expect(watch.pageErrors).toEqual([]);
    });
  });
}
