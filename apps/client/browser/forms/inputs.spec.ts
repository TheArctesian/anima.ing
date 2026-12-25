import { expect, test } from '../test-hub';

test.use({ signedIn: true });

test('DS-04: Tab reaches the native machine picker with the search field’s focus treatment', async ({ page }) => {
  await page.goto('/hosting');
  const row = page.getByRole('toolbar', { name: /Find an application/ });
  const search = row.getByRole('searchbox');
  const machine = row.getByRole('combobox', { name: 'Machine' });
  await search.focus();
  await expect(search).toHaveCSS('outline-style', 'solid');
  const focus = await search.evaluate((node) => {
    const style = getComputedStyle(node);
    return { ring: style.outlineColor, width: style.outlineWidth, surface: style.backgroundColor, height: style.height };
  });
  await page.keyboard.press('Tab');
  await expect(machine).toBeFocused();
  await expect(machine).toHaveCSS('background-color', focus.surface);
  await expect(machine).toHaveCSS('height', focus.height);
  await expect(machine).toHaveCSS('outline-style', 'solid');
  await expect(machine).toHaveCSS('outline-width', focus.width);
  await expect(machine).toHaveCSS('outline-color', focus.ring);
  await expect(machine).toHaveCSS('border-top-color', focus.ring);
  await page.keyboard.press('Shift+Tab');
  await expect(search).toBeFocused();
});

test('DS-04: disabled state includes the leading icon and trailing chevron', async ({ page }) => {
  await page.goto('/hosting');
  const row = page.getByRole('toolbar', { name: /Find an application/ });
  const search = row.getByRole('searchbox');
  const machine = row.getByRole('combobox', { name: 'Machine' });
  // Exercise the native disabled state independently of the toolbar’s data loading.
  const controls = [
    [search, row.locator('.lead')],
    [machine, row.locator('label').filter({ hasText: 'Machine' }).locator('.chevron')],
  ] as const;
  for (const [control, icon] of controls) {
    await expect(icon).toHaveCSS('opacity', '1');
    await control.evaluate((node) => { node.setAttribute('disabled', ''); });
    await expect(control).toBeDisabled();
    const opacity = await control.evaluate((node) => getComputedStyle(node).opacity);
    expect(Number(opacity)).toBeLessThan(1);
    await expect(icon).toHaveCSS('opacity', opacity);
    // Temporarily include the decoration in hit testing to check its actual paint order.
    const above = await icon.evaluate((node) => {
      const { x, y, width, height } = node.getBoundingClientRect();
      node.style.pointerEvents = 'auto';
      const hit = document.elementFromPoint(x + width / 2, y + height / 2);
      node.style.removeProperty('pointer-events');
      return node.contains(hit);
    });
    expect(above).toBe(true);
  }
});
