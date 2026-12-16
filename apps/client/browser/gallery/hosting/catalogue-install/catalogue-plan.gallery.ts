import { mkdirSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { expect, test, type Locator, type Page } from '@playwright/test';
import { getOperationAST, parse } from 'graphql';
import fixture from '../../../../../../crates/anima-cli/tests/it/catalogue/plan.json' with { type: 'json' };
import { ENTRIES } from '../../../../src/lib/catalogue/fixtures/entries';
import { HUB_ORIGIN } from '../../../synthetic/access';
import { installSyntheticHub } from '../../../synthetic/synthetic-hub';
import { HEIGHT, storedSettings, type Mode } from '../../shots';
import { installDesktopShell } from '../../threads/desktop-shell';
import { EVERY_STATE } from '../../threads/scenario';

const FOLDER = fileURLToPath(new URL('../../../../gallery-shots/code-shell/h73/', import.meta.url));
const modes: readonly Mode[] = [
  { width: 1280, theme: 'dark', dyslexic: false, folder: 'desktop-dark' },
  { width: 390, theme: 'light', dyslexic: false, folder: 'phone-light' },
];

const entry = { ...ENTRIES[3], ...fixture.recipe, description: 'A relay with a dedicated data volume and published service ports.', kind: 'APPLICATION' };
const machines = [fixture.machine, fixture.refused].map((node) => ({ node: { ...node, metricsSource: 'DAEMON', readings: null } }));
const targets = [{ id: fixture.machine.id, name: fixture.machine.name }];
const refused = { data: null, errors: [{ message: 'Synthetic inventory refusal.', extensions: { code: 'FORBIDDEN' } }] };
const data = (value: object): object => ({ data: value });
const fixed: Readonly<Record<string, object>> = {
  CatalogueEntries: data({ catalogueEntries: [entry] }),
  HostingMachines: data({ devices: { edges: machines, pageInfo: { hasNextPage: false, endCursor: null } } }),
  Containers: data({ containers: [] }),
  HostingApplies: data({ applicationApplies: [] }),
  CataloguePlanTargets: data({ applicationApplyTargets: targets }),
};


async function attach(page: Page): Promise<string[]> {
  const hub = await installSyntheticHub(page.context(), {});
  await hub.signIn();
  const reads: string[] = [];
  await page.route(`${HUB_ORIGIN}/graphql`, async (route) => {
    const wire = route.request().postDataJSON() as { query: string; variables: { id?: string; deviceId?: string } };
    const operation = getOperationAST(parse(wire.query));
    expect(operation?.operation).not.toBe('mutation');
    const name = operation?.name?.value ?? '';
    if (fixed[name] !== undefined) {
      await route.fulfill({ json: fixed[name] });
      return;
    }
    switch (name) {
      case 'CataloguePlanRecipe':
        expect(wire.variables.id).toBe(entry.id);
        await route.fulfill({ json: data({ catalogueEntry: entry }) });
        return;
      case 'CataloguePlanMachine':
        await route.fulfill({ json: data({ device: machines.find(({ node }) => node.id === wire.variables.id)?.node ?? null }) });
        return;
      case 'CataloguePlanInventory':
        reads.push(wire.variables.deviceId ?? '');
        await route.fulfill({ json: wire.variables.deviceId === fixture.refused.id ? refused : data({ containers: fixture.containers }) });
        return;
      default:
        await route.fallback();
    }
  });
  return reads;
}

for (const mode of modes) {
  test(`H73 target plan at ${mode.width} px, ${mode.theme}`, async ({ page }) => {
    test.skip(process.env['GALLERY_CODE_SHELL'] !== '1', 'Launch the synthetic desktop gallery explicitly.');
    await page.setViewportSize({ width: mode.width, height: HEIGHT });
    await page.emulateMedia({ colorScheme: mode.theme });
    await page.context().addInitScript((settings) => {
      for (const [key, value] of Object.entries(settings)) localStorage.setItem(key, value);
    }, storedSettings(mode));
    await installDesktopShell(page.context(), EVERY_STATE);
    const reads = await attach(page);
    await page.goto(`${HUB_ORIGIN}/hosting/catalogue`);
    await expect(page.getByRole('navigation', { name: 'Hosting sections' })).toBeVisible();
    await page.getByRole('region', { name: 'Entries' }).getByRole('button', { name: /Relay/u }).click();
    const plan = page.getByRole('region', { name: 'Target plan' });
    const select = plan.getByRole('combobox', { name: 'Machine' });
    await select.selectOption(fixture.machine.id);
    await expect(page.getByRole('button', { name: 'Install on Atlas' })).toHaveAttribute('aria-disabled', 'true');
    await plan.getByRole('button', { name: 'Read plan' }).click();
    await expect(plan.getByText('8081/tcp is reported by reader')).toBeVisible();
    await expect(plan.getByText(fixture.recipe.hostingRevision)).toBeVisible();
    await expect(plan.getByText('Required · machine setting unchecked')).toBeVisible();
    await expect(plan.locator('time')).toHaveCount(4);
    expect(await plan.evaluate((node) => node.scrollWidth - node.clientWidth)).toBe(0);
    mkdirSync(FOLDER, { recursive: true });
    await page.evaluate(() => document.fonts.ready);
    await plan.scrollIntoViewIfNeeded();
    await page.screenshot({ animations: 'disabled', path: `${FOLDER}${mode.folder}-observed.png` });

    const recipeOutcome = plan.getByText('Requires an exact listed image digest');
    await recipeOutcome.scrollIntoViewIfNeeded();
    await expect(recipeOutcome).toBeInViewport();
    await page.screenshot({ animations: 'disabled', path: `${FOLDER}${mode.folder}-recipe.png` });
    await checkFocus(page, plan, select);

    await select.selectOption(fixture.refused.id);
    await expect(page.getByRole('button', { name: 'Install on Birch' })).toHaveAttribute('aria-disabled', 'true');
    await expect(plan.getByText('8081/tcp is reported by reader')).toHaveCount(0);
    await plan.getByRole('button', { name: 'Read plan' }).click();
    await expect(plan.getByText('FORBIDDEN', { exact: true })).toBeVisible();
    await expect(plan.getByText('No matching Docker-published port was reported.')).toHaveCount(0);
    await page.getByRole('button', { name: 'Full details' }).click();
    await expect(page.getByRole('dialog')).toHaveCount(0);
    await expect(select).toHaveValue(fixture.refused.id);
    await expect(plan.getByText('FORBIDDEN', { exact: true })).toBeVisible();
    await expect(page.getByRole('button', { name: 'Install on Birch' })).toHaveAttribute('aria-disabled', 'true');
    await page.getByRole('button', { name: 'Back to list' }).click();
    await expect(select).toHaveValue(fixture.refused.id);
    await expect(plan.getByText('FORBIDDEN', { exact: true })).toBeVisible();
    expect(reads).toEqual([fixture.machine.id, fixture.refused.id]);
    await page.screenshot({ animations: 'disabled', path: `${FOLDER}${mode.folder}-refused.png` });
  });
}

async function checkFocus(page: Page, plan: Locator, select: Locator): Promise<void> {
  await select.focus();
  await page.keyboard.press('Shift+Tab');
  const expand = page.getByRole('button', { name: 'Full details' });
  await expect(expand).toBeFocused();
  await page.keyboard.press('Shift+Tab');
  await expect(page.getByRole('button', { name: /^Close( inspector)?$/u })).toBeFocused();
  await page.keyboard.press('Tab');
  await expect(expand).toBeFocused();
  await page.keyboard.press('Tab');
  await expect(select).toBeFocused();
  await page.keyboard.press('Tab');
  await expect(plan.getByRole('button', { name: 'Read again' })).toBeFocused();
  await page.keyboard.press('Tab');
  const install = page.getByRole('button', { name: 'Install on Atlas' });
  await expect(install).toBeFocused();
  await expect(install).toBeInViewport();
}
