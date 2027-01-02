import { IPHONE, expectPhoneFrame } from '../../gallery/code-phone/phone-frame';
import type { Page } from '@playwright/test';
import { onOperations, openSettings, section } from '../../gallery/steps';
import { HUB_ORIGIN } from '../../synthetic/access';
import { installSyntheticHub } from '../../synthetic/synthetic-hub';
import { expect, test } from '../../test-hub';

test.use({ signedIn: true });

const AT = '2026-12-20T09:14:00Z';
const TOKEN = { key: 'token', label: 'API token', secret: true, file: false, required: true, help: 'Make a token with Read & Write.', link: 'https://example.com/', choices: [] };
const NAMES = { hetzner: 'Hetzner Cloud', digitalocean: 'DigitalOcean', vultr: 'Vultr', aws: 'Amazon Web Services', azure: 'Microsoft Azure', google: 'Google Cloud', ovhcloud: 'OVHcloud', proxmox: 'Proxmox VE' };
const named = (key: keyof typeof NAMES) => ({ key, name: NAMES[key], sizedByHand: false });
const source = (id: string, label: string, more: object = {}) => ({
  id, sourceKey: 'github', label, instanceKey: id, health: 'OK', pausedBy: null, lastSyncAt: AT, lastError: null, syncing: false, runs: [], ...more,
});
const cloud = { state: 'CONNECTED', fault: null, currency: 'EUR', monthlyLimit: 40, mostServers: null, monthlyCost: 18.4, unpricedServers: 0 };
const server = { providerId: '1', imported: false, location: 'fsn1', type: 'cx33', state: 'JOINED', fault: null, takesInstall: false, deleteAt: null, idleMinutes: null, endFault: null, device: { id: 'd1' }, account: { id: 'c1', label: 'Studio', provider: { name: NAMES.hetzner } } };

const ANSWERS: Readonly<Record<string, object>> = {
  Sources: { sources: [{ key: 'github', name: 'GitHub', accounts: [source('g1', 'example-studio'), source('g2', 'example-labs', { health: 'PAUSED', pausedBy: 'OPERATOR' })] }, { key: 'dawarich', name: 'Dawarich', accounts: [] }] },
  CloudProviders: { cloudProviders: Object.entries(NAMES).map(([key, name]) => ({ key, name, fields: [TOKEN] })) },
  CloudAccounts: { cloudAccounts: [
    { ...cloud, id: 'c1', label: 'Studio', provider: named('hetzner') },
    { ...cloud, id: 'c2', label: 'Side projects', state: 'FAILING', fault: 'DigitalOcean refused the credentials.', provider: named('digitalocean') },
  ] },
  CloudServers: { cloudServers: [{ ...server, id: 's1', name: 'web-1' }, { ...server, id: 's2', name: 'build-1', idleMinutes: 120 }] },
  CodeHubAccounts: { hubAgentAccounts: [{ id: 'h1', program: 'codex', label: 'Account 1', kind: 'COMPUTER_COPY', deviceId: 'd1', isDefault: true, state: 'WORKING', failure: null, lastWorkedAt: AT, lastFailedAt: null, testing: false, addedAt: AT, signedInAt: AT, bots: [] }] },
  CodeSignInSources: { agentSignInSources: [] },
  CodeHubRunner: { hubRunner: { state: 'READY', version: '0.9.0', slots: 2, activeRuns: 0, programs: [], memoryMib: 8192, processors: 4, seenAt: AT, egress: 'RESTRICTED' } },
};

async function open(page: Page): Promise<void> {
  await onOperations(page, Object.keys(ANSWERS), async (route) => {
    const { query } = route.request().postDataJSON() as { query: string };
    const name = /^\s*query\s+(\w+)/.exec(query)?.[1] ?? '';
    await route.fulfill({ json: { data: ANSWERS[name] } });
  });
  await openSettings(page, 'Integrations');
  await expect(row(page, 'Hetzner Cloud')).toBeVisible();
}

/** The page starts with what is connected. */
async function showAll(page: Page): Promise<void> {
  await page.getByRole('radio', { name: /^All/ }).click();
  await expect(row(page, 'Proxmox VE')).toBeVisible();
}

const list = (page: Page) => section(page, 'Integrations').locator('.list');
const row = (page: Page, name: string) => list(page).getByRole('button', { name });
const detail = (page: Page, name: string) => page.getByRole('region', { name, exact: true });
const sideways = (page: Page) => page.evaluate(() => document.documentElement.scrollWidth - document.documentElement.clientWidth);

async function picture(page: Page, name: string): Promise<void> {
  const folder = process.env['INTEGRATIONS_SHOTS'];
  if (folder !== undefined) await page.screenshot({ path: `${folder}/${name}.png`, animations: 'disabled' });
}

for (const scheme of ['dark', 'light'] as const) {
  test(`ITG-001, ITG-010: beside the list, each row opens its detail (${scheme})`, async ({ page }) => {
    await page.emulateMedia({ colorScheme: scheme, reducedMotion: 'reduce' });
    await page.addInitScript((theme) => { localStorage.setItem('anima.theme', theme); }, scheme);
    await page.setViewportSize({ width: 1440, height: 900 });
    await open(page);
    await expect(list(page).getByRole('listitem')).toHaveCount(4);
    await expect(detail(page, 'Codex')).toBeVisible();
    await picture(page, `wide-connected-${scheme}`);
    await showAll(page);
    await expect(list(page).getByRole('listitem')).toHaveCount(17);
    await picture(page, `wide-agent-${scheme}`);
    await row(page, 'Hetzner Cloud').click();
    await expect(detail(page, 'Hetzner Cloud').getByText('build-1', { exact: true })).toBeVisible();
    await expect(row(page, 'Hetzner Cloud')).toHaveAttribute('aria-current', 'true');
    await picture(page, `wide-cloud-${scheme}`);
    await row(page, 'GitHub').click();
    await expect(detail(page, 'GitHub').getByRole('button', { name: 'Resume' })).toBeVisible();
    await picture(page, `wide-github-${scheme}`);
    await page.getByRole('radio', { name: /Needs attention/ }).click();
    await expect(list(page).getByRole('listitem')).toHaveCount(1);
    expect(await sideways(page)).toBeLessThanOrEqual(0);
  });
}

test('ITG-010: in a phone width the detail takes the place of the list, and Back returns to its row', async ({ page }) => {
  await page.setViewportSize({ width: 390, height: 844 });
  await open(page);
  await page.getByRole('radiogroup', { name: 'Show' }).evaluate((node) => { node.scrollIntoView({ block: 'center' }); });
  await picture(page, 'phone-list');
  await expect(detail(page, 'Codex')).toBeHidden();
  expect(await sideways(page)).toBeLessThanOrEqual(0);
  await row(page, 'DigitalOcean').click();
  await expect(list(page)).toBeHidden();
  await expect(detail(page, 'DigitalOcean').getByRole('heading', { name: 'DigitalOcean' })).toBeFocused();
  await expect(detail(page, 'DigitalOcean').getByText('DigitalOcean refused the credentials.')).toBeVisible();
  await picture(page, 'phone-detail');
  expect(await sideways(page)).toBeLessThanOrEqual(0);
  await page.getByRole('button', { name: 'Back' }).click();
  await expect(row(page, 'DigitalOcean')).toBeFocused();
});

test('ITG-011: Devices keeps the servers and leads to the accounts in Settings', async ({ page }) => {
  await open(page);
  await page.goto(`${HUB_ORIGIN}/devices`);
  await page.getByRole('button', { name: 'Add device' }).first().click();
  await page.getByRole('button', { name: 'Server in your own cloud' }).click();
  const dialog = page.getByRole('dialog');
  await expect(dialog.getByText('web-1', { exact: true })).toBeVisible();
  await expect(dialog.getByRole('button', { name: 'New server' })).toBeVisible();
  await picture(page, 'devices-dialog');
  await dialog.getByRole('link', { name: 'Manage accounts' }).click();
  await expect(row(page, 'Hetzner Cloud')).toBeVisible();
  await expect(page.getByRole('dialog')).toBeHidden();
});

test('ITG-012: a link opens the detail of its integration', async ({ page }) => {
  await open(page);
  await page.goto(`${HUB_ORIGIN}/settings?integration=agent-codex#settings-integrations`);
  await expect(detail(page, 'Codex').getByText(/^Copied from /)).toBeVisible();
});

test('ITG-009, ITG-010: a typed key stays when the search or the category of Settings changes', async ({ page }) => {
  await page.setViewportSize({ width: 1440, height: 900 });
  await open(page);
  await showAll(page);
  await page.getByRole('searchbox', { name: 'Search integrations' }).fill('vultr');
  const token = detail(page, 'Vultr').getByLabel('API token');
  await token.fill('fake-token');
  await page.getByRole('searchbox', { name: 'Search integrations' }).fill('');
  await expect(row(page, 'Proxmox VE')).toBeVisible();
  await expect(token).toHaveValue('fake-token');
  const categories = page.getByRole('navigation', { name: 'Settings sections' });
  await categories.getByRole('link', { name: 'API keys', exact: true }).click();
  await expect(token).toBeHidden();
  await categories.getByRole('link', { name: 'Integrations', exact: true }).click();
  await expect(token).toHaveValue('fake-token');
});

test('ITG-010: Projects leads to GitHub, also when a different integration was opened after the first time', async ({ page, context }) => {
  await (await installSyntheticHub(context, { fixtures: (loaded) => ({ ...loaded, extensionsOn: ['projects'] }) })).signIn();
  await page.setViewportSize({ width: 1440, height: 900 });
  const none = { nodes: [], edges: [], totalCount: 0, pageInfo: { hasNextPage: false, endCursor: null } };
  await onOperations(page, ['Projects', 'ProjectsPlain'], (route) => route.fulfill({ json: { data: { projects: none } } }));
  await open(page);
  const visit = async () => {
    await page.getByRole('link', { name: 'Projects', exact: true }).first().click();
    await page.getByRole('link', { name: 'Settings > Integrations' }).click();
    await expect(detail(page, 'GitHub')).toBeVisible();
  };
  await visit();
  await row(page, 'Codex').click();
  await expect(detail(page, 'Codex')).toBeVisible();
  await expect(page).toHaveURL(/\?integration=agent-codex#settings-integrations$/);
  await visit();
});

test('ITG-014: with Library on, the reading accounts are here, and Library leads to them', async ({ page, context }) => {
  await (await installSyntheticHub(context, { fixtures: (loaded) => ({ ...loaded, extensionsOn: ['library'] }) })).signIn();
  await page.setViewportSize({ width: 1440, height: 900 });
  const shelf = { id: 'r1', provider: 'Goodreads', label: 'Shelf', state: 'ready', checked: AT, nextRun: AT };
  await onOperations(page, ['LibraryConnections'], (route) => route.fulfill({ json: { data: { libraryConnections: [shelf] } } }));
  await open(page);
  await row(page, 'Goodreads').click();
  await expect(detail(page, 'Goodreads').getByRole('button', { name: 'Refresh Shelf' })).toBeVisible();
  await picture(page, 'wide-reading');
  await detail(page, 'Goodreads').getByRole('link', { name: 'Review what it found in Library' }).click();
  await page.getByRole('button', { name: 'Import' }).click();
  await expect(page.getByRole('dialog').getByRole('button', { name: 'Review unmatched' })).toBeVisible();
  await page.getByRole('link', { name: 'Connect or manage accounts in Settings' }).click();
  await expect(page.getByRole('dialog')).toBeHidden();
  await expect(detail(page, 'Hardcover')).toBeVisible();
});

test('ITG-016: the page leads to the places that Anima sends to', async ({ page }) => {
  await open(page);
  await list(page).getByRole('link', { name: 'Notifications' }).click();
  await expect(page).toHaveURL(/#settings-notifications$/);
  await expect(list(page)).toBeHidden();
});

test('IT-3: a coding agent with no sign-in on the hub offers Sign in first, and the copy from a computer', async ({ page }) => {
  await page.setViewportSize({ width: 390, height: 844 });
  await open(page);
  await showAll(page);
  await row(page, 'Claude Code').click();
  const agent = detail(page, 'Claude Code');
  await expect(agent.getByRole('button', { name: 'Sign in with Anthropic', exact: true })).toBeVisible();
  await expect(agent.getByText('Copy from a computer')).toBeVisible();
  await picture(page, 'phone-agent-sign-in');
  expect(await sideways(page)).toBeLessThanOrEqual(0);
  await page.getByRole('button', { name: 'Back' }).click();
  await row(page, 'Codex').click();
  await expect(detail(page, 'Codex').getByRole('button', { name: 'Test', exact: true })).toBeVisible();
  await detail(page, 'Codex').getByRole('button', { name: 'More for this account' }).click();
  await expect(page.getByText('Sign in again', { exact: true })).toBeVisible();
  await expect(page.getByText('Copy again', { exact: true })).toBeVisible();
  await picture(page, 'phone-agent-again');
});

test.describe('Integrations at 320px', () => {
  test.use({ userAgent: IPHONE, hasTouch: true, reducedMotion: 'reduce', viewport: { width: 320, height: 640 } });

  test('return to the filtered account at double text size', async ({ page, watch }, info) => {
    await open(page);
    await page.addStyleTag({ content: ':root { font-size: 200% !important; }' });
    await page.evaluate(() => document.fonts.ready);
    await expectPhoneFrame(page);
    const filter = page.getByRole('radio', { name: /Needs attention/ });
    await filter.scrollIntoViewIfNeeded();
    const capture = (name: string) => page.screenshot({ path: info.outputPath(name + '.png'), animations: 'disabled' });
    expect(await sideways(page)).toBeLessThanOrEqual(0);
    await capture('filters');
    await expect(filter).toBeInViewport({ ratio: 1 });
    await filter.tap();
    const account = row(page, 'DigitalOcean');
    await expect(list(page).getByRole('listitem')).toHaveCount(1);
    await account.press('Enter');
    const heading = detail(page, 'DigitalOcean').getByRole('heading', { name: 'DigitalOcean' });
    await expect(heading).toBeFocused();
    await capture('account');
    await expect(heading).toBeInViewport({ ratio: 1 });
    await page.getByRole('button', { name: 'Back', exact: true }).tap();
    await expect(account).toBeFocused();
    await capture('return');
    await expect(account).toBeInViewport({ ratio: 1 });
    const bar = page.getByRole('navigation', { name: 'Main', exact: true });
    const bottom = await account.evaluate(element => element.getBoundingClientRect().bottom);
    expect(bottom).toBeLessThanOrEqual(await bar.evaluate(element => element.getBoundingClientRect().top));
    await expect(filter).toHaveAttribute('aria-checked', 'true');
    expect(await sideways(page)).toBeLessThanOrEqual(0);
    expect(watch.pageErrors).toEqual([]);
  });
});
