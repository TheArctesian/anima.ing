import type { Page } from '@playwright/test';
import { onOperations, openSettings, section } from '../../../gallery/steps';
import { expect } from '../../../test-hub';

// The steps that the tests of Settings > Integrations share.

export const WIDTHS = [{ width: 1440, height: 900 }, { width: 390, height: 844 }] as const;

type Variables = Readonly<Record<string, unknown>>;

/** What the hub says to each operation: the same each time, or from its variables. */
export type Answers = Readonly<Record<string, object | ((variables: Variables) => object)>>;

/** Opens the page with a hub that says `answers`. `heard` gets each operation before its answer. */
export async function openIntegrations(page: Page, answers: Answers, heard?: (name: string, variables: Variables) => void): Promise<void> {
  await onOperations(page, Object.keys(answers), async (route) => {
    const { query, variables } = route.request().postDataJSON() as { query: string; variables: Variables };
    const name = /^\s*(?:query|mutation)\s+(\w+)/.exec(query)?.[1] ?? '';
    heard?.(name, variables);
    const answer = answers[name];
    await route.fulfill({ json: { data: typeof answer === 'function' ? (answer as (variables: Variables) => object)(variables) : answer } });
  });
  await openSettings(page, 'Integrations');
}

/** The button of one integration, in the list or on the first page. */
export const tile = (page: Page, name: string) => section(page, 'Integrations').getByRole('button', { name });

export async function expectNoSideScroll(page: Page): Promise<void> {
  expect(await page.evaluate(() => document.documentElement.scrollWidth - document.documentElement.clientWidth)).toBeLessThanOrEqual(0);
}

/** Keeps a picture when INTEGRATIONS_SHOTS names a folder, for a comparison with the mockup. */
export async function picture(page: Page, name: string): Promise<void> {
  const folder = process.env['INTEGRATIONS_SHOTS'];
  if (folder !== undefined) await page.screenshot({ path: `${folder}/${name}.png`, animations: 'disabled' });
}
