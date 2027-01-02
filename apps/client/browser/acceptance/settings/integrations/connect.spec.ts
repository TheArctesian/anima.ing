import type { BrowserContext, Page } from '@playwright/test';
import { ANDROID, expectPhoneFrame, IPHONE } from '../../../gallery/code-phone/phone-frame';
import { onOperations, openSettings, section } from '../../../gallery/steps';
import { HUB_ORIGIN } from '../../../synthetic/access';
import type { SyntheticHub } from '../../../synthetic/synthetic-hub';
import { expect, test } from '../../../test-hub';

// IT-9: from the open page with nothing connected to a working connection, with the clicks that a person makes.
test.use({ signedIn: true, reducedMotion: 'reduce' });

const ANTHROPIC = 'https://claude.com/cai/oauth/authorize?redirect_uri=https://platform.claude.com/oauth/code/callback';
const OPENAI = 'https://auth.openai.com/codex/device';
const CODE = 'AB12-CD34E';
const GITHUB = `${HUB_ORIGIN}/connect/github`;
const ATTEMPT = { id: 'g1', phase: 'AT_GITHUB', startedBy: 'USER', expiresAt: '2030-01-01T00:00:00Z', pageUrl: GITHUB, appSlug: null, ownerLogin: null, installUrl: null, appSettingsUrl: null, failure: null, message: null, account: null };
const TOKEN = { key: 'token', label: 'API token', secret: true, file: false, required: true, help: 'Make a token with Read & Write.', link: 'https://example.com/', choices: [] };
const HETZNER = { key: 'hetzner', name: 'Hetzner Cloud', sizedByHand: false };
const WIDTHS = [{ width: 1440, height: 900 }, { width: 390, height: 844 }] as const;

const heldAccount = (program: string, more: object = {}) => ({
  id: `${program}-1`, program, label: 'Account 1', kind: 'HUB_SIGN_IN', deviceId: null, isDefault: true, state: 'NOT_USED', failure: null, lastWorkedAt: null, lastFailedAt: null,
  testing: false, addedAt: '2026-12-31T10:00:00Z', signedInAt: '2026-12-31T10:00:00Z', bots: [], ...more,
});

interface Held {
  accounts: object[];
  clouds: object[];
  replies: unknown[];
  attempt: object | null;
  attemptReads: number;
}

async function openEmpty(page: Page, context: BrowserContext): Promise<Held> {
  const held: Held = { accounts: [], clouds: [], replies: [], attempt: null, attemptReads: 0 };
  const answers: Record<string, () => object> = {
    Sources: () => ({ sources: [{ key: 'github', name: 'GitHub', accounts: [] }, { key: 'dawarich', name: 'Dawarich', accounts: [] }] }),
    CloudProviders: () => ({ cloudProviders: [{ key: 'hetzner', name: 'Hetzner Cloud', fields: [TOKEN] }] }),
    CloudAccounts: () => ({ cloudAccounts: held.clouds }),
    CloudServers: () => ({ cloudServers: [] }),
    CodeHubAccounts: () => ({ hubAgentAccounts: held.accounts }),
    CodeSignInSources: () => ({ agentSignInSources: [] }),
    CodeHubRunner: () => ({ hubRunner: null }),
    GithubBrowserFlow: () => ({ sources: [{ key: 'github', connectPageUrl: GITHUB }] }),
    GithubConnect: () => ({ githubConnect: held.attempt }),
    StartGithubConnect: () => ({ startGithubConnect: ATTEMPT }),
    OpenGithubConnect: () => ({ openGithubConnect: { url: `${GITHUB}?once=sample` } }),
    CodeHubAccountSignInReply: () => ({ replyHubAgentSignIn: true }),
    ConnectCloudAccount: () => ({ connectCloudAccount: { id: 'c1' } }),
  };
  // The pages of the vendors, so that nothing leaves the test. The clipboard is a stand-in: the engine would use the one of the computer.
  for (const pages of [`${new URL(ANTHROPIC).origin}/**`, `${new URL(OPENAI).origin}/**`, `${GITHUB}**`]) await context.route(pages, (route) => route.fulfill({ contentType: 'text/html', body: '<h1>Vendor</h1>' }));
  await page.addInitScript(() => {
    const seen = { clicks: 0, copied: [] as string[] };
    Object.assign(window, { seen });
    const clipboard = {
      write: async ([first]: ClipboardItem[]) => { seen.copied.push(await (await (first as ClipboardItem).getType('text/plain')).text()); },
      writeText: (text: string) => { seen.copied.push(text); return Promise.resolve(); },
    };
    Object.defineProperty(navigator, 'clipboard', { value: clipboard });
    document.addEventListener('click', (event) => { if (event.isTrusted) seen.clicks += 1; }, true);
  });
  await onOperations(page, Object.keys(answers), async (route) => {
    const { query, variables } = route.request().postDataJSON() as { query: string; variables: unknown };
    const name = /^\s*(?:query|mutation)\s+(\w+)/.exec(query)?.[1] ?? '';
    if (name === 'StartGithubConnect') held.attempt = ATTEMPT;
    if (name === 'GithubConnect') held.attemptReads += 1;
    if (name === 'CodeHubAccountSignInReply') held.replies.push(variables);
    if (name === 'ConnectCloudAccount') held.clouds = [{ id: 'c1', label: 'Hetzner Cloud', state: 'CONNECTED', fault: null, currency: 'EUR', monthlyLimit: null, mostServers: null, monthlyCost: 0, unpricedServers: 0, provider: HETZNER }];
    await route.fulfill({ json: { data: answers[name]?.() } });
  });
  await openSettings(page, 'Integrations');
  await expect(page.getByRole('heading', { name: 'Connect the services that you use' })).toBeVisible();
  await page.evaluate(() => { (window as unknown as { seen: { clicks: number } }).seen.clicks = 0; });
  return held;
}

const seen = (page: Page) => page.evaluate(() => (window as unknown as { seen: { clicks: number; copied: string[] } }).seen);
const tile = (page: Page, name: string) => section(page, 'Integrations').getByRole('button', { name });
const sideways = (page: Page) => page.evaluate(() => document.documentElement.scrollWidth - document.documentElement.clientWidth);

/** The value of a paste, with no use of the clipboard of the computer. It goes where the focus is. */
const paste = (page: Page, value: string) => page.evaluate((text) => {
  const field = document.activeElement;
  if (!(field instanceof HTMLInputElement)) throw new Error('The focus is not in a field.');
  field.value = text;
  field.dispatchEvent(new InputEvent('input', { bubbles: true, inputType: 'insertFromPaste' }));
}, value);

const push = (hub: SyntheticHub, state: string, at: { url?: string; code?: string } = {}) =>
  hub.push('CodeHubAccountSignIn', { hubAgentSignIn: { session: 's1', state, url: at.url ?? null, code: at.code ?? null, expiresAt: null } });

async function picture(page: Page, name: string): Promise<void> {
  const folder = process.env['INTEGRATIONS_SHOTS'];
  if (folder !== undefined) await page.screenshot({ path: `${folder}/${name}.png`, animations: 'disabled' });
}

for (const size of WIDTHS) {
  test.describe(`at ${String(size.width)} px`, () => {
    test.use({ viewport: size });

    test('IT-9: Claude Code takes one click and one paste', async ({ page, context, hub }) => {
      const held = await openEmpty(page, context);
      const vendor = page.waitForEvent('popup');
      await tile(page, 'Claude Code').click();
      await expect.poll(() => push(hub, 'CHALLENGE', { url: ANTHROPIC })).toBe(1);
      await expect((await vendor).getByRole('heading', { name: 'Vendor' })).toBeVisible();
      const dialog = page.getByRole('dialog', { name: 'Connect Claude Code' });
      await expect(dialog.getByText('Check that the page is from Anthropic and names Claude Code.')).toBeVisible();
      await expect(dialog.getByLabel('Approve it at Anthropic, then paste the code here')).toBeFocused();
      await picture(page, `connect-claude-${String(size.width)}`);
      await paste(page, `${'a'.repeat(40)}#${'b'.repeat(40)}`);
      await expect.poll(() => held.replies).toEqual([{ session: 's1', code: `${'a'.repeat(40)}#${'b'.repeat(40)}` }]);
      held.accounts = [heldAccount('claude_code')];
      push(hub, 'SUCCEEDED');
      await expect(dialog).toBeHidden();
      await expect(page.getByText('The hub is signed in to Claude Code')).toBeVisible();
      await expect(page.getByRole('link', { name: 'Start a session' })).toBeFocused();
      expect((await seen(page)).clicks).toBe(1);
      await picture(page, `connected-claude-${String(size.width)}`);
      expect(await sideways(page)).toBeLessThanOrEqual(0);
    });

    test('IT-9: Codex takes one click, and its code is on the clipboard before its page opens', async ({ page, context, hub }) => {
      const held = await openEmpty(page, context);
      const vendor = page.waitForEvent('popup');
      await tile(page, 'Codex').click();
      await expect.poll(() => push(hub, 'CHALLENGE', { url: OPENAI, code: CODE })).toBe(1);
      await expect((await vendor).getByRole('heading', { name: 'Vendor' })).toBeVisible();
      await expect(page.getByRole('dialog').getByText(CODE)).toBeVisible();
      await picture(page, `connect-codex-${String(size.width)}`);
      held.accounts = [heldAccount('codex')];
      push(hub, 'SUCCEEDED');
      await expect(page.getByText('The hub is signed in to Codex')).toBeVisible();
      expect(await seen(page)).toEqual({ clicks: 1, copied: [CODE] });
    });

    test('IT-9 CVM-035: a cloud opens its own form with the focus in the key, and then its first server', async ({ page, context }) => {
      await openEmpty(page, context);
      await tile(page, 'Hetzner Cloud').click();
      const dialog = page.getByRole('dialog', { name: 'Connect Hetzner Cloud' });
      await expect(dialog.getByLabel('API token')).toBeFocused();
      await picture(page, `connect-hetzner-${String(size.width)}`);
      await page.keyboard.type('fake-token');
      await dialog.getByRole('button', { name: 'Connect', exact: true }).click();
      await expect(dialog).toBeHidden();
      await expect(page.getByText('Hetzner Cloud is connected')).toBeVisible();
      await expect(page.getByRole('button', { name: 'Make server' })).toBeVisible();
      expect((await seen(page)).clicks).toBe(2);
      await picture(page, `connected-hetzner-${String(size.width)}`);
    });

  });
}

test('IT-9: GitHub takes one click to its page', async ({ page, context }) => {
  const held = await openEmpty(page, context);
  const vendor = page.waitForEvent('popup');
  await tile(page, 'GitHub').click();
  const tab = await vendor;
  await expect(tab.getByRole('heading', { name: 'Vendor' })).toBeVisible();
  expect(tab.url()).toBe(`${GITHUB}?once=sample`);
  await expect(page.getByRole('dialog', { name: 'Connect GitHub' }).getByRole('button', { name: 'Continue in browser' })).toBeVisible();
  expect((await seen(page)).clicks).toBe(1);
  await picture(page, 'connect-github');
  const dialog = page.getByRole('dialog', { name: 'Connect GitHub' });
  const help = dialog.getByRole('button', { name: 'About creating a GitHub App' });
  await page.keyboard.press('Tab');
  await help.focus();
  await expect(help).toHaveAttribute('aria-expanded', 'true');
  await page.keyboard.press('Escape');
  await expect(dialog).toBeVisible({ timeout: 1500 });
  await expect(help).toBeFocused({ timeout: 1500 });
  await expect(help).toHaveAttribute('aria-expanded', 'false');
  const reads = held.attemptReads;
  await page.waitForTimeout(500);
  expect(held.attemptReads - reads, 'an open connection is not read again and again').toBe(0);
  await page.keyboard.press('Escape');
  await expect(dialog).toBeHidden();
});

test('IT-9: Make a bot opens the form of a new bot', async ({ page, context, hub }) => {
  const held = await openEmpty(page, context);
  await tile(page, 'Codex').click();
  await expect.poll(() => push(hub, 'CHALLENGE', { url: OPENAI, code: CODE })).toBe(1);
  held.accounts = [heldAccount('codex')];
  push(hub, 'SUCCEEDED');
  await page.getByRole('link', { name: 'Make a bot' }).click();
  await expect(page).toHaveURL(/\/code$/);
  await expect(page.getByRole('dialog', { name: 'New bot' })).toBeVisible();
  await picture(page, 'new-bot');
});

for (const size of WIDTHS) {
  test.describe(`the choice at ${String(size.width)} px`, () => {
    test.use({ viewport: size });

    test('ITG-009: Add searches each kind, and Back returns to the choice', async ({ page, context }) => {
      await openEmpty(page, context);
      expect(await sideways(page)).toBeLessThanOrEqual(0);
      await picture(page, `first-use-${String(size.width)}`);
      await section(page, 'Integrations').getByRole('button', { name: 'Add', exact: true }).click();
      const dialog = page.getByRole('dialog');
      await expect(dialog.getByRole('button', { name: /^Codex/ })).toBeVisible();
      await picture(page, `add-${String(size.width)}`);
      await dialog.getByRole('searchbox').fill('dawa');
      await dialog.getByRole('button', { name: /^Dawarich/ }).click();
      await expect(dialog.getByLabel('Address')).toBeFocused();
      const address = await dialog.getByLabel('Address').boundingBox();
      const key = await dialog.getByLabel('API key', { exact: true }).boundingBox();
      const name = await dialog.getByLabel('Name (optional)').boundingBox();
      if (!address || !key || !name) throw new Error('Missing Dawarich fields');
      expect(Math.abs(address.x - key.x)).toBeLessThan(1);
      expect(Math.abs(address.x + address.width - name.x - name.width)).toBeLessThan(1);
      if (size.width === 1440) {
        expect(Math.abs(key.y - name.y)).toBeLessThan(1);
        expect(key.x + key.width).toBeLessThan(name.x);
      } else {
        expect(name.y).toBeGreaterThan(key.y + key.height);
        expect(key.width).toBeCloseTo(address.width);
      }
      expect(await sideways(page)).toBeLessThanOrEqual(0);
      await picture(page, `connect-dawarich-${String(size.width)}`);
      await dialog.getByRole('button', { name: 'All integrations' }).click();
      await expect(page.getByRole('dialog', { name: 'Add an integration' })).toBeVisible();
      expect(await sideways(page)).toBeLessThanOrEqual(0);
    });
  });
}

async function refuseCopies(page: Page): Promise<void> {
  // Refuse automatic and manual writes until the retry. The restored method writes only to the fixture.
  await page.evaluate(() => {
    const clipboard = navigator.clipboard;
    const write = clipboard.writeText;
    clipboard.write = () => Promise.reject(new DOMException('Refused', 'NotAllowedError'));
    clipboard.writeText = () => Promise.reject(new DOMException('Refused', 'NotAllowedError'));
    window.addEventListener('allow-copy', () => { clipboard.writeText = write; }, { once: true });
  });
}

test('IT-9, LOG-007: retry a refused Codex copy by keyboard without announcing the device code', async ({ page, context, hub }) => {
  await openEmpty(page, context);
  await refuseCopies(page);
  await tile(page, 'Codex').press('Enter');
  await expect.poll(() => push(hub, 'CHALLENGE', { url: OPENAI, code: CODE })).toBe(1);
  const dialog = page.getByRole('dialog', { name: 'Connect Codex' });
  await expect(dialog.getByRole('link', { name: 'Open the OpenAI page' })).toBeVisible();
  const group = dialog.getByRole('group', { name: 'Paste this code at OpenAI' });
  const copy = group.getByRole('button', { name: 'Copy the code' });
  const status = group.getByRole('status');
  const code = group.locator('code');
  await expect(code).toHaveText(CODE);
  const inAttribute = await dialog.evaluate((root, text) => [root, ...root.querySelectorAll('*')].some((node) =>
    node.getAttributeNames().some((name) => node.getAttribute(name)?.includes(text))
  ), CODE);
  expect(inAttribute).toBe(false);
  await expect(status).toBeEmpty();
  await expect(dialog.locator('[aria-live], [role="status"], [role="alert"]').filter({ hasText: CODE })).toHaveCount(0);
  await copy.press('Enter');
  await expect(status).toHaveText('Could not copy. Select the code and copy it.');
  await expect(code).toBeVisible();
  await expect(copy).toBeFocused();
  expect((await seen(page)).copied).toEqual([]);

  await page.evaluate(() => { window.dispatchEvent(new Event('allow-copy')); });
  await page.keyboard.press('Space');
  await expect(status).toHaveText('Copied');
  await expect(copy).toBeFocused();
  expect((await seen(page)).copied).toEqual([CODE]);
  expect(context.pages()).toHaveLength(1);
  await dialog.getByRole('button', { name: 'Cancel sign-in' }).press('Enter');
  await expect(group).toHaveCount(0);
  await expect(page.getByText(CODE)).toHaveCount(0);
});

for (const [phone, userAgent, width, height, theme] of [
  ['iPhone', IPHONE, 320, 640, 'dark'],
  ['Android', ANDROID, 390, 844, 'light'],
] as const) {
  test.describe(`Codex copy on ${phone} at ${String(width)}px`, () => {
    test.use({ userAgent, viewport: { width, height }, hasTouch: true, colorScheme: theme });

    test('IT-9: tap to recover from a refused copy without leaving the phone challenge', async ({ page, context, hub }, info) => {
      await page.addInitScript((value) => { localStorage.setItem('anima.theme', value); }, theme);
      await openEmpty(page, context);
      await refuseCopies(page);
      await tile(page, 'Codex').tap();
      await expect.poll(() => push(hub, 'CHALLENGE', { url: OPENAI, code: CODE })).toBe(1);
      const dialog = page.getByRole('dialog', { name: 'Connect Codex' });
      await expect(dialog.getByRole('link', { name: 'Open the OpenAI page' })).toBeVisible();
      const group = dialog.getByRole('group', { name: 'Paste this code at OpenAI' });
      const copy = group.getByRole('button', { name: 'Copy the code' });
      const status = group.getByRole('status');
      const capture = async (name: string) => {
        await expectPhoneFrame(page);
        await expect(copy).toBeInViewport({ ratio: 1 });
        await expect(status).toBeInViewport({ ratio: 1 });
        await expect(group.locator('code')).toHaveText(CODE);
        expect(await sideways(page)).toBeLessThanOrEqual(0);
        await page.screenshot({ path: info.outputPath(name + '.png'), animations: 'disabled', scale: 'css' });
      };
      await copy.tap();
      await expect(status).toHaveText('Could not copy. Select the code and copy it.');
      expect((await seen(page)).copied).toEqual([]);
      await capture('refused');

      await page.evaluate(() => { window.dispatchEvent(new Event('allow-copy')); });
      await copy.tap();
      await expect(status).toHaveText('Copied');
      expect((await seen(page)).copied).toEqual([CODE]);
      expect(context.pages()).toHaveLength(1);
      await capture('recovered');
      await dialog.getByRole('button', { name: 'Cancel sign-in' }).tap();
      await expect(page.getByText(CODE)).toHaveCount(0);
      expect(hub.recording.foreignRequests).toBe(0);
    });
  });
}
