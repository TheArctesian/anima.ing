import { expect, test } from '../test-hub';

test.use({ signedIn: true });

test('DS-03 NAV-005: keyboard navigation survives collapse and Escape returns to Live sessions', async ({ page }) => {
  await page.goto('/settings#settings-appearance');
  const nav = page.getByRole('navigation', { name: 'Main', exact: true });
  const settings = nav.getByRole('link', { name: 'Settings' });
  await expect(settings).toHaveAttribute('aria-current', 'page');
  const collapse = nav.getByRole('button', { name: 'Collapse sidebar' });
  await collapse.press('Enter');
  const expand = nav.getByRole('button', { name: 'Expand sidebar' });
  await expect(expand).toHaveAttribute('aria-expanded', 'false');
  await expect(settings).toHaveAttribute('title', 'Settings');
  const live = nav.getByRole('button', { name: /^Live sessions/ });
  await live.press('Space');
  const group = page.getByRole('group', { name: 'Live sessions' });
  await expect(group).toBeVisible();
  await page.keyboard.press('Tab');
  await expect.poll(() => group.evaluate(node => node.contains(document.activeElement))).toBe(true);
  await page.keyboard.press('Escape');
  await expect(group).toBeHidden();
  await expect(live).toBeFocused();
  await expand.press('Enter');
  await expect(collapse).toHaveAttribute('aria-expanded', 'true');
  await expect(settings).toHaveAttribute('aria-current', 'page');
});

test.describe('Phone destinations', () => {
  test.use({ viewport: { width: 320, height: 640 }, hasTouch: true, reducedMotion: 'reduce' });

  test('DS-03 MOB-010: five touch targets stay clear of each other and select Hosting', async ({ page }) => {
    await page.goto('/settings#settings-appearance');
    const nav = page.getByRole('navigation', { name: 'Main', exact: true });
    const links = nav.getByRole('link');
    await expect(links).toHaveCount(5);
    await page.evaluate(() => document.fonts.ready);
    const boxes = await links.evaluateAll(nodes => nodes.map(node => node.getBoundingClientRect().toJSON()));
    let edge = 0;
    for (const box of boxes) {
      expect(box.left).toBeGreaterThanOrEqual(edge);
      expect(box.width).toBeGreaterThanOrEqual(44);
      expect(box.height).toBeGreaterThanOrEqual(44);
      expect(box.bottom).toBeLessThanOrEqual(640);
      edge = box.right;
    }
    expect(edge).toBeLessThanOrEqual(320);
    const hosting = nav.getByRole('link', { name: 'Hosting' });
    await hosting.tap();
    await expect(hosting).toHaveAttribute('aria-current', 'page');
    await expect(nav.locator('[aria-current="page"]')).toHaveCount(1);
    await expect(page.getByRole('combobox', { name: 'Hosting section' })).toBeVisible();
  });
});
