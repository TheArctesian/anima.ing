import { expect, test } from '../../../test-hub';
import { outsideMarked } from '../../../gallery/code-shell/outside';
import { installDesktopShell } from '../../../gallery/threads/desktop-shell';
import { EVERY_STATE, IDS } from '../../../gallery/threads/scenario';

test.use({ signedIn: true, reducedMotion: 'reduce', viewport: { width: 1280, height: 800 } });

test('DS-10: a new inbox distinguishes an empty history from a project filter', async ({ page, context }, info) => {
  await installDesktopShell(context, { ...EVERY_STATE, rows: [], listings: [], running: [], updates: [] });
  await page.goto('/code');
  await expect(page.getByText('No threads yet', { exact: true })).toBeVisible();
  await expect(page.getByRole('button', { name: 'Show all projects' })).toHaveCount(0);
  await page.screenshot({ path: info.outputPath('empty.png'), scale: 'css' });
});

for (const large of [false, true]) {
  const project = large ? 'CheckoutServiceAvailabilityAndMaintenanceHistory' : 'spikes';
  test('DS-10: reset a settled project filter by keyboard for ' + project, async ({ page, context }, info) => {
    const rows = EVERY_STATE.rows.map(row => row['id'] === IDS.earlier
      ? { ...row, folder: '/Users/you/' + project } : row);
    const fixture = outsideMarked({ ...EVERY_STATE, rows }, rows.map(row => String(row['id'])));
    const listings = fixture.listings.map(row => row['thread'] === IDS.earlier ? { ...row, settled_at: '@-100' } : row);
    await installDesktopShell(context, { ...fixture, listings });
    await page.addInitScript(theme => localStorage.setItem('anima.theme', theme), large ? 'light' : 'dark');
    await page.goto('/code');
    const active = page.getByText('Review the sign-in flow', { exact: true }).first();
    await expect(active).toBeVisible();
    const filter = page.getByRole('button', { name: /^Filter threads by project/ });
    await filter.press('Enter');
    const search = page.getByRole('combobox', { name: 'Search projects' });
    await search.fill(project);
    await expect(page.getByRole('option', { name: project, exact: true })).toBeVisible();
    await search.press('ArrowDown');
    await search.press('Enter');
    await expect(search).toHaveCount(0);
    if (large) await page.evaluate(() => { document.documentElement.style.fontSize = '150%'; });
    const reset = page.getByRole('button', { name: 'Show all projects' });
    const label = page.getByText('No active threads in ' + project, { exact: true });
    await expect(label).toBeVisible();
    const tip = page.getByRole('tooltip', { name: 'Filter threads by project' });
    await expect(filter).toBeFocused();
    for (let i = 0; i < 4 && !await reset.evaluate(el => el === document.activeElement); i++) {
      await page.keyboard.press(info.project.name === 'webkit' && process.platform === 'darwin' ? 'Alt+Tab' : 'Tab');
    }
    await expect(reset).toBeFocused();
    await expect(tip).toHaveCount(0);
    await page.screenshot({ path: info.outputPath('filtered.png'), scale: 'css' });
    expect(await label.evaluate(el => el.scrollWidth - el.clientWidth)).toBeLessThanOrEqual(1);
    const history = page.getByRole('group', { name: 'History', exact: true });
    const bounds = await page.getByRole('complementary', { name: 'Threads of this computer' }).boundingBox();
    const arrows = await history.boundingBox();
    expect(bounds).not.toBeNull();
    expect(arrows).not.toBeNull();
    if (bounds && arrows) expect(arrows.x + arrows.width).toBeLessThanOrEqual(bounds.x + bounds.width);
    await reset.press('Enter');
    await expect(reset).toHaveCount(0);
    await expect(active).toBeVisible();
    await expect(filter).toHaveAccessibleName('Filter threads by project');
    await expect(filter).toBeFocused();
    await expect(tip).toBeVisible();
    await expect(tip).toHaveCSS('opacity', '1');
    const hint = await tip.boundingBox();
    expect(hint).not.toBeNull();
    if (arrows && hint) expect(hint.y).toBeGreaterThanOrEqual(arrows.y + arrows.height);
    await page.screenshot({ path: info.outputPath('tip.png'), scale: 'css' });
    await page.keyboard.press('Escape');
    await expect(tip).toHaveCount(0);
    await expect(filter).toBeFocused();
    await page.screenshot({ path: info.outputPath('restored.png'), scale: 'css' });
  });
}
