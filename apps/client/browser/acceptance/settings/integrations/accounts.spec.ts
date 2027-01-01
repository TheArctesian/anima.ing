import type { Page } from '@playwright/test';
import { onOperations, openSettings } from '../../../gallery/steps';
import type { SyntheticHub } from '../../../synthetic/synthetic-hub';
import { expect, test } from '../../../test-hub';

// IT-10: several accounts of one coding agent, against the operations of the hub (TH255 to TH257).
test.use({ signedIn: true, reducedMotion: 'reduce' });

const AT = '2026-12-31T10:00:00Z';
const OPENAI = 'https://auth.openai.com/codex/device';
const account = (id: string, label: string, more: object = {}) => ({
  id, program: 'codex', label, kind: 'HUB_SIGN_IN', deviceId: null, isDefault: false, state: 'WORKING', failure: null, lastWorkedAt: AT, lastFailedAt: null,
  testing: false, addedAt: AT, signedInAt: AT, bots: [] as string[], ...more,
});
type Account = ReturnType<typeof account>;

interface Asked { readonly name: string; readonly variables: Readonly<Record<string, unknown>> }

/** A hub that holds accounts and does what the page asks of them. */
async function openCodex(page: Page, first: readonly Account[]) {
  const held = { accounts: [...first], asked: [] as Asked[] };
  const put = (id: unknown, more: object) => { held.accounts = held.accounts.map((each) => (each.id === id ? { ...each, ...more } : each)); };
  const answers: Record<string, (variables: Asked['variables']) => object> = {
    CodeHubAccounts: () => ({ hubAgentAccounts: held.accounts }),
    CodeHubAccountRename: ({ id, label }) => { put(id, { label }); return { renameHubAgentAccount: { id } }; },
    CodeHubAccountDefault: ({ id }) => { held.accounts = held.accounts.map((each) => ({ ...each, isDefault: each.id === id })); return { setDefaultHubAgentAccount: { id } }; },
    CodeHubAccountRemove: ({ id }) => { held.accounts = held.accounts.filter((each) => each.id !== id); return { removeHubAgentAccount: true }; },
    CodeHubAccountKey: ({ label }) => {
      held.accounts = [...held.accounts, account('h2', String(label), { kind: 'API_KEY', state: 'NOT_USED', lastWorkedAt: null })];
      return { addHubAgentAccountKey: { id: 'h2' } };
    },
    CodeHubAccountTest: ({ id }) => { put(id, { testing: true }); return { testHubAgentAccount: { id } }; },
  };
  await onOperations(page, Object.keys(answers), async (route) => {
    const { query, variables } = route.request().postDataJSON() as { query: string; variables: Asked['variables'] };
    const name = /^\s*(?:query|mutation)\s+(\w+)/.exec(query)?.[1] ?? '';
    if (name !== 'CodeHubAccounts') held.asked.push({ name, variables });
    await route.fulfill({ json: { data: answers[name]?.(variables) } });
  });
  await page.context().route(`${new URL(OPENAI).origin}/**`, (route) => route.fulfill({ contentType: 'text/html', body: '<h1>Vendor</h1>' }));
  await openSettings(page, 'Integrations');
  await page.locator('.list').getByRole('button', { name: 'Codex' }).click();
  await expect(detail(page).getByText('Test uses a little of the account.')).toBeVisible();
  return { held, put };
}

const detail = (page: Page) => page.getByRole('region', { name: 'Codex', exact: true });
const line = (page: Page, label: string) => detail(page).getByRole('listitem').filter({ hasText: label });
const sideways = (page: Page) => page.evaluate(() => document.documentElement.scrollWidth - document.documentElement.clientWidth);
const push = (hub: SyntheticHub, state: string) =>
  hub.push('CodeHubAccountSignIn', { hubAgentSignIn: { session: 's1', state, url: state === 'CHALLENGE' ? OPENAI : null, code: state === 'CHALLENGE' ? 'AB12-CD34E' : null, expiresAt: AT } });

async function picture(page: Page, name: string): Promise<void> {
  const folder = process.env['INTEGRATIONS_SHOTS'];
  if (folder !== undefined) await page.screenshot({ path: `${folder}/${name}.png`, animations: 'disabled' });
}

const A_KEY = `sk-proj-${'x'.repeat(30)}`;
const WORK = account('h1', 'Work', { isDefault: true, bots: ['docs', 'triage'] });
const REFUSED = account('h2', 'Personal', { state: 'NEEDS_SIGN_IN', failure: 'REFUSED', lastFailedAt: AT });

for (const size of [{ width: 1440, height: 900 }, { width: 390, height: 844 }]) {
  test.describe(`at ${String(size.width)} px`, () => {
    test.use({ viewport: size });

    test('THR-342, THR-347: each account has its state, and a test shows its result in the row', async ({ page }) => {
      const { held, put } = await openCodex(page, [WORK, REFUSED]);
      await expect(line(page, 'Work')).toContainText('Default');
      await expect(line(page, 'Personal')).toContainText('OpenAI refused it');
      await expect(line(page, 'Personal').getByRole('button', { name: 'Sign in again: Personal' })).toBeVisible();
      await picture(page, `accounts-${String(size.width)}`);
      expect(await sideways(page)).toBeLessThanOrEqual(0);
      await line(page, 'Work').getByRole('button', { name: 'Test: Work' }).click();
      await expect(line(page, 'Work')).toContainText('Testing now');
      put('h1', { testing: false, state: 'NEEDS_SIGN_IN', failure: 'REFUSED', lastFailedAt: AT });
      await expect(line(page, 'Work')).toContainText('OpenAI refused it');
      expect(held.asked).toEqual([{ name: 'CodeHubAccountTest', variables: { id: 'h1' } }]);
    });

    test('THR-341: a second account takes one click, and one account shows no name', async ({ page, hub }) => {
      const { held } = await openCodex(page, [account('h1', 'Account 1', { isDefault: true })]);
      await expect(detail(page).getByText('Account 1')).toHaveCount(0);
      // Codex waits for the copy before opening its page. Keep both clipboard paths inside this test.
      const copies = await page.evaluateHandle(() => {
        const values: string[] = [];
        const clipboard = {
          write: async ([item]: ClipboardItem[]) => {
            if (!item) throw new Error('Missing clipboard item');
            values.push(await (await item.getType('text/plain')).text());
          },
          writeText: (value: string) => { values.push(value); return Promise.resolve(); },
        };
        Object.defineProperty(navigator, 'clipboard', { value: clipboard });
        return values;
      });
      const vendor = page.waitForEvent('popup');
      await detail(page).getByRole('button', { name: 'Add account' }).click();
      await expect.poll(() => push(hub, 'CHALLENGE')).toBe(1);
      await expect((await vendor).getByRole('heading', { name: 'Vendor' })).toBeVisible();
      expect(await copies.jsonValue()).toEqual(['AB12-CD34E']);
      held.accounts.push(account('h2', 'Account 2', { state: 'NOT_USED', lastWorkedAt: null }));
      push(hub, 'SUCCEEDED');
      await expect(page.getByRole('dialog')).toBeHidden();
      await expect(line(page, 'Account 2')).toContainText('Not used yet');
      await expect(line(page, 'Account 1')).toContainText('Default');
      await picture(page, `accounts-added-${String(size.width)}`);
    });

    test('THR-344: an API key becomes an account, and the page does not keep it', async ({ page }) => {
      const { held } = await openCodex(page, [account('h1', 'Account 1', { isDefault: true })]);
      await detail(page).getByRole('button', { name: 'Add account' }).click();
      const dialog = page.getByRole('dialog');
      await dialog.getByText('Use an API key').click();
      await expect(dialog.getByText('OpenAI bills each request.')).toBeVisible();
      await dialog.getByLabel('API key').fill(A_KEY);
      await picture(page, `accounts-key-${String(size.width)}`);
      expect(await sideways(page)).toBeLessThanOrEqual(0);
      await dialog.getByRole('button', { name: 'Save the key' }).click();
      await expect(dialog).toBeHidden();
      await expect(line(page, 'Account 2')).toContainText('API key');
      await expect(line(page, 'Account 2')).toContainText('Not used yet');
      expect(held.asked).toEqual([{ name: 'CodeHubAccountKey', variables: { program: 'codex', key: A_KEY, label: 'Account 2' } }]);
      expect(await page.content()).not.toContain(A_KEY);
      expect(page.url()).not.toContain(A_KEY);
    });
  });
}

test('THR-342: Make default and Remove ask first, then the hub has the change', async ({ page }) => {
  const { held } = await openCodex(page, [WORK, REFUSED]);
  const choose = async (label: string, action: string) => {
    await line(page, label).getByRole('button', { name: `More for ${label}` }).click();
    await line(page, label).getByText(action, { exact: true }).click();
  };
  await choose('Personal', 'Make default');
  await page.getByRole('dialog').getByRole('button', { name: 'Make default' }).click();
  await expect(line(page, 'Personal')).toContainText('Default');
  await choose('Work', 'Remove');
  await expect(page.getByRole('dialog')).toContainText('2 bots use it.');
  expect(held.asked).toHaveLength(1);
  await page.getByRole('dialog').getByRole('button', { name: 'Remove' }).click();
  await expect(detail(page).getByText('Work', { exact: true })).toHaveCount(0);
  expect(held.asked.map(({ name, variables }) => [name, variables])).toEqual([['CodeHubAccountDefault', { id: 'h2' }], ['CodeHubAccountRemove', { id: 'h1' }]]);
});
