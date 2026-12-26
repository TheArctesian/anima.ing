import type { Locator, Page } from '@playwright/test';
import { ENTRIES } from '../../../../src/lib/catalogue/fixtures/entries';
import { HUB_ORIGIN } from '../../../synthetic/access';
import { expect, test } from '../../../test-hub';

test.use({ signedIn: true, reducedMotion: 'reduce' });

const DIGEST = 'sha256:' + '0a'.repeat(32);
const FILE = `services:
  media:
    image: example/media@${DIGEST}
    ports:
      - {target: 7359, published: 17359, protocol: udp}
      - {target: 8096, published: 9096}
    volumes:
      - {type: volume, source: library, target: /config}
      - {type: bind, source: /films, target: /media}
volumes:
  library: {}
`;

async function serve(page: Page) {
  const writes: string[] = [];
  await page.route(HUB_ORIGIN + '/graphql', async route => {
    const { query } = route.request().postDataJSON() as { query: string };
    if (query.includes('mutation Catalogue')) {
      writes.push(query);
      return route.abort();
    }
    if (query.includes('query HostingMachines')) {
      return route.fulfill({ json: { data: { devices: { edges: [], pageInfo: { hasNextPage: false, endCursor: null } } } } });
    }
    if (!query.includes('query CatalogueEntries')) return route.fallback();
    const catalogueEntries = ENTRIES.map(entry => entry.id === 'jellyfin'
      ? { ...entry, composeFile: FILE, digests: [DIGEST] }
      : { ...entry, composeFile: 'services: [', digests: [] });
    return route.fulfill({ json: { data: { catalogueEntries } } });
  });
  return writes;
}

async function capture(target: Locator, name: string) {
  await target.evaluate(node => node.scrollIntoView({ block: 'center' }));
  await expect(target).toBeInViewport({ ratio: 0.99 });
  expect(await target.evaluate(node => node.scrollWidth <= node.clientWidth)).toBe(true);
  await target.page().screenshot({ path: test.info().outputPath(name + '.png'), animations: 'disabled', scale: 'css' });
}

async function closeSheet(page: Page, activate: (control: Locator) => Promise<void>) {
  const sheet = page.getByRole('dialog');
  const title = sheet.getByRole('heading', { name: 'PostgreSQL', exact: true });
  const right = await title.evaluate(node => {
    const range = document.createRange();
    range.selectNodeContents(node);
    return { end: range.getBoundingClientRect().right, fragments: range.getClientRects().length };
  });
  const close = sheet.getByRole('button', { name: 'Close', exact: true });
  const hit = await close.boundingBox();
  if (!hit) throw new Error('Missing sheet close action');
  expect(right.end).toBeLessThanOrEqual(hit.x - 4);
  expect(right.fragments).toBe(1);
  expect(Math.min(hit.width, hit.height)).toBeGreaterThanOrEqual(44);
  await activate(close);
  await expect(sheet).toHaveCount(0);
}

async function checkRequirements(overview: Locator, width: number) {
  if (width === 320) {
    const stacked = await overview.evaluate(node => Array.from(node.querySelectorAll('dt'), label => {
      const term = label.getBoundingClientRect();
      const value = label.nextElementSibling?.getBoundingClientRect();
      return value !== undefined && value.top >= term.bottom && value.left === term.left;
    }));
    expect(stacked).toEqual([true, true, true]);
  }
  await expect(overview.locator('dt')).toHaveText(['Published ports', 'Named volumes', 'Bind mounts']);
  await expect(overview.locator('dd')).toHaveText(['9096/tcp, 17359/udp', 'library', '1']);
}

for (const width of [320, 390, 1024, 1280, 1440]) {
  const phone = width < 768;
  const activate = (control: Locator) => phone ? control.tap() : control.press('Enter');
  test.describe('H56 recipe inspection at ' + String(width) + 'px', () => {
    test.use({ viewport: { width, height: 844 }, hasTouch: phone });

    test('inspect ports, storage and pinned image then switch to an unreadable recipe', async ({ page, watch }) => {
      const theme = phone || width === 1440 ? 'light' : 'dark';
      await page.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
      const writes = await serve(page);
      await page.goto('/hosting/catalogue');
      await expect(page.locator('html')).toHaveAttribute('data-theme', theme);
      const entries = page.getByRole('region', { name: 'Entries' });
      const row = entries.getByRole('button', { name: /jellyfin/ });
      await activate(row);
      const about = page.getByRole('region', { name: 'About jellyfin' });
      const overview = about.getByRole('region', { name: 'Recipe requirements' });
      await expect(overview.locator('dd')).toHaveText(['9096/tcp, 17359/udp', 'library', '1']);
      await page.evaluate(async enlarged => {
        if (enlarged) document.documentElement.style.fontSize = '200%';
        await document.fonts.ready;
      }, width === 320);
      await checkRequirements(overview, width);
      await capture(overview, 'overview');
      const details = about.getByText('Recipe details and image digests', { exact: true });
      await activate(details);
      const digest = about.getByText(DIGEST, { exact: true });
      await expect(about.getByRole('switch', { name: /\/dev\/dri/ })).toBeDisabled();
      await capture(digest, 'digest');
      const source = about.getByText('Compose file', { exact: true });
      await activate(source);
      const file = about.locator('pre');
      await expect(file).toHaveText(FILE);
      await capture(source, 'compose');
      expect(await file.evaluate(node => {
        node.scrollLeft = node.scrollWidth;
        return node.scrollLeft + node.clientWidth >= node.scrollWidth - 1;
      })).toBe(true);
      await activate(source);
      await expect(file).toBeHidden();
      await expect(digest).toBeVisible();
      await activate(details);
      await expect(digest).toBeHidden();
      // At compact desktop width the sidebar leaves room only for a sheet.
      await activate(width <= 1024 ? page.getByRole('dialog').getByRole('button', { name: 'Close', exact: true })
        : page.getByRole('button', { name: 'Close inspector' }));
      await expect(row).toBeFocused();
      await activate(entries.getByRole('button', { name: /PostgreSQL/ }));
      const unavailable = page.getByRole('region', { name: 'Recipe requirements' });
      await expect(unavailable).toContainText('Port and storage requirements unavailable.');
      await expect(unavailable.locator('dd')).toHaveCount(0);
      await capture(unavailable, 'unavailable');
      if (width <= 1024) await closeSheet(page, activate);
      expect(writes).toEqual([]);
      expect(watch.pageErrors).toEqual([]);
    });
  });
}
