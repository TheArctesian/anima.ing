import { mkdirSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { expect, test, type Page } from '@playwright/test';
import { NOW, serveRoutes, type DnsState } from '../../../acceptance/hosting/routes/synthetic-dns';
import { HUB_ORIGIN } from '../../../synthetic/access';
import { installSyntheticHub } from '../../../synthetic/synthetic-hub';
import { HEIGHT, storedSettings, type Mode } from '../../shots';
import { installDesktopShell } from '../../threads/desktop-shell';
import { EVERY_STATE } from '../../threads/scenario';

const FOLDER = fileURLToPath(new URL('../../../../gallery-shots/code-shell/h355/', import.meta.url));
const MODES: readonly Mode[] = ([[1440, 'dark'], [1440, 'light'], [1280, 'dark'], [390, 'dark'], [390, 'light']] as const)
  .map(([width, theme]) => ({ width, theme, dyslexic: false, folder: `${String(width)}-${theme}` }));

const press = (page: Page, name: string) => page.getByRole('button', { name, exact: true }).first().click();
const list = (page: Page, name: string) => page.getByRole('group', { name: 'Lists of Routes' }).getByRole('button', { name: new RegExp(`^${name}`, 'u') }).click();
/** The states of the mockup docs/mockup/routes/domains.html, in its own words. */
const SHOTS: readonly (readonly [string, DnsState, (page: Page) => Promise<void>])[] = [
  ['hosts', 'connected', () => Promise.resolve()],
  ['none', 'unconnected', () => Promise.resolve()],
  ['none-domains', 'unconnected', (page) => list(page, 'Domains')],
  ['stopped-domains', 'stopped', (page) => list(page, 'Domains')],
  ['domains', 'connected', (page) => list(page, 'Domains')],
  ['redirects', 'connected', (page) => list(page, 'Redirects')],
  ['streams', 'connected', (page) => list(page, 'Streams')],
  ['certs', 'connected', (page) => list(page, 'Certificates')],
  ['zone', 'connected', async (page) => {
    await list(page, 'Domains');
    await press(page, 'example.com');
  }],
  ['name', 'connected', (page) => press(page, 'wiki.example.com')],
  ['menu', 'connected', (page) => press(page, 'Actions for media.example.com')],
  ['add', 'connected', (page) => press(page, 'Add a route')],
  ['token', 'unconnected', (page) => press(page, 'Connect')],
  ['connect', 'connected', async (page) => {
    await list(page, 'Domains');
    await press(page, 'Connect a domain');
  }],
  ['manage', 'connected', async (page) => {
    await list(page, 'Domains');
    await press(page, 'Cloudflare');
  }],
  ['record', 'connected', async (page) => {
    await list(page, 'Domains');
    await press(page, 'example.com');
    await press(page, 'Add a record');
  }],
  ['review', 'connected', (page) => press(page, 'Review')],
];

for (const mode of MODES) {
  test(`H355 Routes by domain at ${String(mode.width)} px, ${mode.theme}`, async ({ page }) => {
    test.skip(process.env['GALLERY_CODE_SHELL'] !== '1', 'Launch the synthetic desktop gallery explicitly.');
    test.setTimeout(180_000);
    await page.setViewportSize({ width: mode.width, height: HEIGHT });
    await page.emulateMedia({ colorScheme: mode.theme });
    await page.clock.setFixedTime(new Date(NOW));
    await page.context().addInitScript((settings) => {
      for (const [key, value] of Object.entries(settings)) localStorage.setItem(key, value);
    }, storedSettings(mode));
    await installDesktopShell(page.context(), EVERY_STATE);
    const hub = await installSyntheticHub(page.context(), {});
    await hub.signIn();
    mkdirSync(`${FOLDER}${mode.folder}`, { recursive: true });
    for (const [name, state, act] of SHOTS) {
      await page.unrouteAll({ behavior: 'ignoreErrors' });
      await serveRoutes(page, state);
      await page.goto(`${HUB_ORIGIN}/hosting/routes`);
      await expect(page.getByRole('button', { name: 'media.example.com', exact: true })).toBeVisible();
      if (state === 'connected') await expect(page.getByRole('button', { name: 'Review', exact: true })).toBeVisible();
      await act(page);
      await page.evaluate(() => document.fonts.ready);
      await expect.poll(() => page.evaluate(() => document.getAnimations().filter((each) => each.playState === 'running').length)).toBe(0);
      await page.screenshot({ scale: 'css', path: `${FOLDER}${mode.folder}/${name}.png` });
      expect(await page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth), name).toBe(true);
    }
  });
}
