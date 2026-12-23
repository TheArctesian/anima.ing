import { expect, test } from '../test-hub';

test.use({ signedIn: true });

test('U33, U34, U36: Catalogue and paired devices open on a previous hub', async ({ page }) => {
  const reads = new Set<string>();
  await page.route('**/graphql', async (route) => {
    const { query } = route.request().postDataJSON() as { query: string };
    const operation = /query\s+(\w+)/u.exec(query)?.[1] ?? '';
    reads.add(operation);
    const missing = (field: string, type: string) =>
      route.fulfill({ json: { errors: [{ message: `Unknown field "${field}" on type "${type}".` }] } });
    switch (operation) {
      case 'CatalogueEntries': return missing('signIn', 'CatalogueEntry');
      case 'CatalogueRecipes': return route.fulfill({ json: { data: { catalogueEntries: [] } } });
      case 'LinkDevices': return missing('sentBytes', 'LinkDevice');
      case 'LinkDevicesWithPresence': return route.fulfill({ json: { data: { linkDevices: [] } } });
      default: return route.fallback();
    }
  });
  await page.goto('/hosting/catalogue');
  await expect(page.getByText('No apps to install yet')).toBeVisible();
  await page.getByText('Paired Android devices', { exact: true }).click();
  await expect(page.getByText(/No paired devices\. Invite/u)).toBeVisible();
  for (const operation of ['CatalogueEntries', 'CatalogueRecipes', 'LinkDevices', 'LinkDevicesWithPresence']) {
    expect(reads.has(operation)).toBe(true);
  }
  await expect(page).toHaveTitle(/Catalogue/u);
  await page.getByRole('link', { name: 'Applications', exact: true }).click();
  await expect(page).toHaveTitle(/Applications/u);
  for (const width of [1280, 900, 640]) {
    await page.setViewportSize({ width, height: 800 });
    await expect(page.getByRole('heading', { name: 'Applications', exact: true })).toBeVisible();
    expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBeLessThanOrEqual(width);
  }
});
