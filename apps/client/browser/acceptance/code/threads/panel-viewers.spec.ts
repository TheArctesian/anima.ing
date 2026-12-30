import type { Locator } from '@playwright/test';
import { expect, test } from '../../../test-hub';

// The regular thread Files route is source-only. These interactive surfaces require the specimen build.
test.skip(process.env['GALLERY_CODE_KIT'] !== '1', 'Build with VITE_ANIMA_SPECIMEN=1 and run the Code kit.');
test.use({ signedIn: true, reducedMotion: 'reduce', viewport: { width: 1440, height: 920 } });

async function capture(surface: Locator, name: string) {
  await surface.evaluate(node => node.scrollIntoView({ block: 'center', behavior: 'instant' }));
  await expect(surface).toBeInViewport({ ratio: 1 });
  await surface.screenshot({ path: test.info().outputPath(name + '.png'), scale: 'css', animations: 'disabled' });
}

async function files(panel: Locator) {
  const file = panel.getByRole('tab', { name: '+page.svelte' });
  const filesTab = panel.getByRole('tab', { name: 'Files' });
  const explorer = panel.getByRole('complementary', { name: 'File explorer' });
  const readme = panel.getByRole('treeitem', { name: /README\.md/ });
  const metadata = panel.getByRole('treeitem', { name: /package\.json/ });
  await expect(file).toHaveAttribute('aria-selected', 'true');
  await expect(explorer.getByRole('separator', { name: 'Resize file explorer' })).toBeVisible();
  await expect(readme).toBeVisible();
  await expect(metadata).toBeVisible();
  await capture(panel, 'explorer');
  await file.press('Delete');
  await expect(file).toHaveCount(0);
  await expect(filesTab).toHaveAttribute('aria-selected', 'true');
  await expect(explorer).toHaveCount(0);
  await panel.getByRole('button', { name: 'Refresh workspace files' }).press('Control+f');
  const search = panel.getByRole('searchbox', { name: 'Search anima files' });
  await expect(search).toBeFocused();
  await expect(metadata).toBeVisible();
  await search.fill('README');
  await expect(readme).toBeVisible();
  await expect(metadata).toHaveCount(0);
  await capture(panel, 'filtered');
  await search.press('Escape');
  await expect(search).toHaveValue('');
  await expect(search).not.toBeFocused();
  await expect(metadata).toBeVisible();
  await filesTab.press('Delete');
  await expect(panel.getByRole('tab')).toHaveCount(0);
  const choices = panel.getByRole('list', { name: 'Open a surface' });
  await choices.getByRole('button', { name: /^Browser/ }).press('f');
  await expect(panel.page().getByText('Last action: open surface files', { exact: true })).toHaveCount(1);
  await capture(panel, 'empty');
}

async function markdown(surface: Locator) {
  const rendered = surface.getByRole('region', { name: 'Rendered markdown' });
  const source = surface.getByRole('region', { name: 'File contents' });
  await expect(rendered).toContainText('Only a path of this application is accepted.');
  await expect(rendered).not.toContainText('title: Sign-in');
  await surface.getByRole('button', { name: 'Show markdown source' }).press('Enter');
  await expect(rendered).toHaveCount(0);
  await expect(source).toContainText('title: Sign-in');
  await capture(surface, 'source');
  await surface.getByRole('button', { name: 'Show rendered markdown' }).press('Enter');
  await expect(source).toHaveCount(0);
  await expect(rendered).not.toContainText('title: Sign-in');
  await capture(surface, 'rendered');
  await rendered.press('Control+a');
  const selected = await rendered.evaluate(node => {
    const selection = window.getSelection();
    return selection?.rangeCount && node.contains(selection.getRangeAt(0).commonAncestorContainer)
      ? selection.toString() : '';
  });
  expect(selected).toContain('Only a path of this application is accepted.');
  expect(selected).not.toContain('title: Sign-in');
}

async function image(surface: Locator, tab: string) {
  const zoom = surface.getByRole('group', { name: 'Image zoom' });
  const fit = zoom.getByRole('button', { name: 'Fit image' });
  const picture = surface.getByRole('button', { name: 'Zoom mark.svg' }).locator('img');
  const canvas = surface.getByRole('region', { name: 'Image', exact: true });
  const fits = () => canvas.evaluate(node => node.scrollWidth <= node.clientWidth && node.scrollHeight <= node.clientHeight);
  await expect(surface.getByText('640 × 400')).toBeVisible();
  await expect(fit).toHaveAttribute('aria-pressed', 'true');
  await expect.poll(fits).toBe(true);
  await zoom.getByRole('button', { name: 'Actual image size' }).press('Enter');
  await expect(picture).toHaveCSS('width', '640px');
  await zoom.getByRole('button', { name: 'Zoom in' }).press('Enter');
  await expect(zoom).toContainText('125%');
  await expect(picture).toHaveCSS('width', '800px');
  await expect.poll(fits).toBe(false);
  await capture(surface, 'zoomed');
  await surface.page().keyboard.press(tab);
  await expect(fit).toBeFocused();
  await expect(fit).toHaveCSS('outline-style', 'solid');
  await surface.page().keyboard.press('Space');
  await expect(fit).toHaveAttribute('aria-pressed', 'true');
  await expect.poll(fits).toBe(true);
  await expect(picture).toBeInViewport({ ratio: 1 });
  await capture(surface, 'fit');
}

for (const theme of ['light', 'dark'] as const) {
  test('Navigate the panel file tree and recover rendered and fitted views in ' + theme, async ({ page, browserName, watch }) => {
    await page.emulateMedia({ colorScheme: theme });
    await page.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
    await page.goto('/code-kit/panel');
    await page.evaluate(() => document.fonts.ready);
    await page.mouse.move(1, 1);
    const right = page.getByRole('region', { name: 'Right panel', exact: true });
    await files(right.getByRole('complementary', { name: 'Panel', exact: true }));
    await markdown(page.getByRole('region', { name: 'File, markdown' }));
    const tab = browserName === 'webkit' && process.platform === 'darwin' ? 'Alt+Tab' : 'Tab';
    await image(page.getByRole('region', { name: 'File, image' }), tab);
    expect(watch.pageErrors).toEqual([]);
  });
}
