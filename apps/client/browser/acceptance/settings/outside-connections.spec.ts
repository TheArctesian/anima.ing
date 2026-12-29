import { expect, test } from '../../test-hub';

test.use({ signedIn: true, reducedMotion: 'reduce', hasTouch: true });

for (const width of [320, 390, 800]) {
  test('SET-001: Outside connections keeps the local choice at ' + String(width) + 'px', async ({ page, watch }) => {
    await page.setViewportSize({ width, height: 844 });
    await page.addInitScript(() => {
      localStorage.setItem('anima.typeface.ui', 'opendyslexic');
      localStorage.setItem('anima.theme', 'light');
    });
    await page.goto('/settings#settings-outside-connections');
    const streets = page.getByRole('switch', { name: 'Worldwide streets and 3D buildings' });
    await expect(streets).toHaveAttribute('aria-checked', 'false');
    await expect(streets).toHaveAccessibleDescription(/OpenFreeMap receives the hub’s IP and the areas viewed/);
    await streets.evaluate(node => node.scrollIntoView({ block: 'center' }));
    const edge = await streets.evaluate(node => {
      const box = node.getBoundingClientRect();
      const x = box.left + box.width / 2;
      const y = box.top + box.height / 2;
      const points: [number, number][] = [[x - 21, y], [x + 21, y], [x, y - 21], [x, y + 21]];
      return { x, y: y + 21, hits: points.map(([a, b]) => document.elementFromPoint(a, b) === node) };
    });
    expect(edge.hits).toEqual([true, true, true, true]);
    await page.touchscreen.tap(edge.x, edge.y);
    await expect(streets).toHaveAttribute('aria-checked', 'true');
    await streets.press('Space');
    await expect(streets).toHaveAttribute('aria-checked', 'false');
    await streets.press('Space');
    await expect(streets).toHaveAttribute('aria-checked', 'true');
    await expect(streets).toBeFocused();
    await page.reload();
    await expect(streets).toHaveAttribute('aria-checked', 'true');
    const active = page.getByRole('navigation', { name: 'Settings sections' }).locator('[aria-current="page"]');
    await expect(active).toHaveAccessibleName('Outside connections');
    await page.evaluate(async () => { await document.fonts.ready; });
    await expect(active).toBeInViewport({ ratio: 0.99, timeout: 2500 });
    await page.screenshot({ path: test.info().outputPath('choice.png'), animations: 'disabled', scale: 'css' });
    await page.evaluate(async () => {
      document.documentElement.style.fontSize = '200%';
      await document.fonts.ready;
    });
    if (width < 600) {
      await expect(active).toBeInViewport({ ratio: 0.99, timeout: 2500 });
      expect(await active.evaluate(node => node.scrollWidth - node.clientWidth)).toBe(0);
      await page.screenshot({ path: test.info().outputPath('active-large.png'), animations: 'disabled', scale: 'css' });
    }
    await streets.evaluate(node => node.scrollIntoView({ block: 'center' }));
    await page.screenshot({ path: test.info().outputPath('enabled.png'), animations: 'disabled', scale: 'css' });
    await expect(streets).toBeInViewport({ ratio: 1 });
    await streets.tap();
    await expect(streets).toHaveAttribute('aria-checked', 'false');
    for (const name of ['Integrations', 'Notifications']) {
      const link = page.locator('a.section').getByText(name, { exact: true });
      await link.scrollIntoViewIfNeeded();
      await expect(link).toBeInViewport({ ratio: 1 });
    }
    await page.reload();
    await expect(streets).toHaveAttribute('aria-checked', 'false');
    expect(watch.pageErrors).toEqual([]);
  });
}

test('SET-004: a collapsed desktop group does not hide phone navigation', async ({ page, watch }) => {
  await page.setViewportSize({ width: 1280, height: 720 });
  await page.goto('/settings#settings-outside-connections');
  const nav = page.getByRole('navigation', { name: 'Settings sections' });
  const group = nav.getByRole('button', { name: 'Connections', exact: true });
  const active = nav.getByRole('link', { name: 'Outside connections', exact: true });
  // The link inventory inserts a row above Connections. Wait for the selected link
  // to return to view after the sidebar adjusts its scroll position.
  await expect(nav.getByRole('link', { name: 'Devices on the link', exact: true })).toBeAttached();
  await expect(active).toHaveAttribute('aria-current', 'page');
  await expect(group).toHaveAttribute('aria-expanded', 'true');
  await expect(active).toBeInViewport({ ratio: 0.99 });
  await group.click();
  await expect(group).toHaveAttribute('aria-expanded', 'false');
  await expect(active).toBeHidden();
  await page.setViewportSize({ width: 320, height: 640 });
  await expect(active).toBeInViewport({ ratio: 0.99 });
  await expect(active).toHaveAttribute('aria-current', 'page');
  await page.setViewportSize({ width: 1280, height: 720 });
  await expect(group).toHaveAttribute('aria-expanded', 'false');
  await expect(active).toBeHidden();
  expect(watch.pageErrors).toEqual([]);
});

test('SET-004: keyboard focus stays visible beside the selected section at double text size', async ({ page, browserName }) => {
  await page.setViewportSize({ width: 320, height: 740 });
  await page.goto('/settings#settings-hub');
  const nav = page.getByRole('navigation', { name: 'Settings sections' });
  const current = nav.getByRole('link', { name: 'Hub', exact: true });
  await expect(current).toHaveAttribute('aria-current', 'page');
  // LinkDevices inserts the next link asynchronously. Until it arrives, Tab goes to Notifications.
  const focused = nav.getByRole('link', { name: 'Devices on the link', exact: true });
  await expect(focused).toBeVisible();
  await page.evaluate(async () => {
    document.documentElement.style.fontSize = '200%';
    await document.fonts.ready;
  });
  await current.focus();
  const tab = browserName === 'webkit' && process.platform === 'darwin' ? 'Alt+Tab' : 'Tab';
  await page.keyboard.press(tab);
  await expect(focused).toBeFocused();
  await page.evaluate(() => new Promise<void>(resolve => requestAnimationFrame(() => requestAnimationFrame(() => resolve()))));
  await expect(focused).toBeInViewport({ ratio: 0.99, timeout: 2500 });
  await expect(current).toHaveAttribute('aria-current', 'page');
});
