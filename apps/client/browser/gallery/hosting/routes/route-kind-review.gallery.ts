import { mkdirSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { expect, test } from '@playwright/test';
import { getOperationAST, parse } from 'graphql';
import { HUB_ORIGIN } from '../../../synthetic/access';
import { installSyntheticHub } from '../../../synthetic/synthetic-hub';
import { HEIGHT, storedSettings, type Mode } from '../../shots';
import { installDesktopShell } from '../../threads/desktop-shell';
import { EVERY_STATE } from '../../threads/scenario';

const FOLDER = fileURLToPath(new URL('../../../../gallery-shots/code-shell/h110/', import.meta.url));
const DEVICE = '0190a000-0000-7000-8002-000000000012';
const APPLICATION = '0190a000-0000-7000-8009-000000000001';
const SHOTS: readonly { readonly mode: Mode; readonly kind: 'Redirect' | 'TCP stream' | 'UDP stream' }[] = [
  { kind: 'Redirect', mode: { width: 390, theme: 'light', dyslexic: false, folder: 'phone-light' } },
  { kind: 'TCP stream', mode: { width: 1280, theme: 'dark', dyslexic: false, folder: 'desktop-dark' } },
  { kind: 'UDP stream', mode: { width: 390, theme: 'dark', dyslexic: false, folder: 'phone-dark' } },
];

for (const { mode, kind } of SHOTS) {
  test(`H110 reviews ${kind} at ${mode.width}px without a mutation`, async ({ page }) => {
    test.skip(process.env['GALLERY_CODE_SHELL'] !== '1', 'Launch the synthetic desktop gallery explicitly.');
    await page.setViewportSize({ width: mode.width, height: HEIGHT });
    await page.emulateMedia({ colorScheme: mode.theme });
    await page.context().addInitScript(({ settings, hosted, origin }) => {
      for (const [key, value] of Object.entries(settings)) localStorage.setItem(key, value);
      if (hosted) localStorage.setItem('anima.hostedHub', origin);
    }, { settings: storedSettings(mode), hosted: kind === 'Redirect', origin: HUB_ORIGIN });
    await installDesktopShell(page.context(), EVERY_STATE);
    const hub = await installSyntheticHub(page.context(), {});
    await hub.signIn();

    const mutations: string[] = [];
    await page.route(`${HUB_ORIGIN}/graphql`, async (route) => {
      const request = route.request().postDataJSON() as { query: string };
      const operation = getOperationAST(parse(request.query));
      const name = operation?.name?.value ?? 'Unknown';
      if (operation?.operation === 'mutation') mutations.push(name);
      if (name === 'RouteMachines') {
        await route.fulfill({ json: { data: { devices: { edges: [{ node: { id: DEVICE, name: 'atlas', ssh: { enabled: true } } }] } } } });
      } else if (name === 'Containers') {
        await route.fulfill({ json: { data: { containers: [{
          id: '1'.repeat(64), name: 'mail', managedApplicationId: APPLICATION, composeProject: 'Mail relay',
          ports: ['0.0.0.0:993->993/tcp', '0.0.0.0:1194->1194/udp'],
        }] } } });
      } else {
        await route.fallback();
      }
    });

    await page.goto(`${HUB_ORIGIN}/hosting/routes`);
    await page.getByRole('button', { name: 'Add a route', exact: true }).click();
    await page.getByRole('radio', { name: kind, exact: true }).click();
    const application = page.getByRole('combobox', { name: 'Application', exact: true });
    await application.selectOption({ label: await application.locator('option').filter({ hasText: 'Mail relay' }).textContent() ?? '' });
    await page.getByLabel('Name', { exact: true }).fill('mail.example.test');
    if (kind === 'Redirect') {
      await page.getByLabel('Redirect to', { exact: true }).fill('https://archive.example.test/Guides/Getting-Started?from=mail');
      await expect(page.getByRole('radio', { name: 'TCP stream', exact: true })).toBeHidden();
    } else {
      await page.getByLabel('Port of the hub', { exact: true }).fill(kind === 'TCP stream' ? '9993' : '41194');
      await page.getByRole('radio', { name: 'Public', exact: true }).click();
      await page.getByLabel('Protocol', { exact: true }).selectOption(kind === 'TCP stream' ? 'imaps' : 'openvpn');
    }
    await page.getByRole('button', { name: 'Review route' }).click();
    const review = page.getByRole('region', { name: `Review ${kind === 'Redirect' ? 'redirect' : kind}`, exact: true });
    await expect(review.getByRole('heading')).toBeFocused();
    await expect(review).toContainText(APPLICATION);
    await expect(review).toContainText(DEVICE);
    await expect(page.getByRole('button', { name: 'Add route', exact: true })).toBeEnabled();
    expect(mutations).toEqual([]);
    expect(await page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth)).toBe(true);

    await page.evaluate(() => document.fonts.ready);
    mkdirSync(FOLDER, { recursive: true });
    await page.screenshot({ path: `${FOLDER}${mode.folder}-review.png` });
  });
}
