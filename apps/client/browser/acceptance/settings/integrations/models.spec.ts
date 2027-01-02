import type { Page } from '@playwright/test';
import { onOperations, openSettings, section } from '../../../gallery/steps';
import { expect, test } from '../../../test-hub';

// ITG-017: from the open page with nothing connected to the models of a provider in the programs of the person.
test.use({ signedIn: true, reducedMotion: 'reduce' });

interface Provider { readonly name: string; readonly kind: string; readonly place: string; readonly models: readonly string[]; readonly connectedAt: string }
const MODELS = ['anthropic/claude-sonnet', 'cognitivecomputations/dolphin-mistral-24b-venice-edition', 'openai/gpt-mini', 'qwen/qwen-coder', 'qwen/qwen-max'];

async function open(page: Page) {
  const held = { providers: [] as Provider[] };
  const answers: Record<string, (variables: Readonly<Record<string, unknown>>) => object> = {
    Sources: () => ({ sources: [] }), CloudProviders: () => ({ cloudProviders: [] }), CloudAccounts: () => ({ cloudAccounts: [] }), CloudServers: () => ({ cloudServers: [] }), CodeHubAccounts: () => ({ hubAgentAccounts: [] }),
    ModelProviders: () => ({ modelUpstreams: held.providers }),
    ModelProviderCatalogue: ({ search }) => ({ modelUpstreamCatalogue: MODELS.filter((model) => model.includes(String(search))) }),
    ModelProviderConnect: ({ input }) => {
      const { name, kind, place } = input as Provider;
      held.providers = [...held.providers, { name, kind, place, models: [], connectedAt: '2027-01-02T09:00:00Z' }];
      return { connectModelUpstream: { name } };
    },
    ModelProviderOffer: ({ name, models }) => {
      held.providers = held.providers.map((each) => (each.name === name ? { ...each, models: models as string[] } : each));
      return { setModelUpstreamModels: { name } };
    },
  };
  await onOperations(page, Object.keys(answers), async (route) => {
    const { query, variables } = route.request().postDataJSON() as { query: string; variables: Readonly<Record<string, unknown>> };
    const name = /^\s*(?:query|mutation)\s+(\w+)/.exec(query)?.[1] ?? '';
    await route.fulfill({ json: { data: answers[name]?.(variables) } });
  });
  await openSettings(page, 'Integrations');
}

const sideways = (page: Page) => page.evaluate(() => document.documentElement.scrollWidth - document.documentElement.clientWidth);

async function picture(page: Page, name: string): Promise<void> {
  const folder = process.env['INTEGRATIONS_SHOTS'];
  if (folder !== undefined) await page.screenshot({ path: `${folder}/${name}.png`, animations: 'disabled' });
}

for (const size of [{ width: 1440, height: 900 }, { width: 390, height: 844 }]) {
  test.describe(`at ${String(size.width)} px`, () => {
    test.use({ viewport: size });

    test('ITG-017: OpenRouter takes one key, then the person chooses its models', async ({ page }) => {
      await open(page);
      const first = section(page, 'Integrations').getByRole('button', { name: 'OpenRouter' });
      await first.scrollIntoViewIfNeeded();
      await picture(page, `models-first-${String(size.width)}`);
      await first.click();
      const dialog = page.getByRole('dialog', { name: 'Connect OpenRouter' });
      await expect(dialog.getByLabel('API key')).toBeFocused();
      await picture(page, `models-connect-${String(size.width)}`);
      await page.keyboard.type('fake-key');
      await dialog.getByRole('button', { name: 'Agree and connect' }).click();
      await expect(dialog).toBeHidden();
      await expect(page.getByText('OpenRouter is connected. Now choose its models')).toBeVisible();
      const detail = page.getByRole('region', { name: 'OpenRouter', exact: true });
      await detail.getByRole('searchbox').fill('qwen');
      await expect(detail.getByText('openai/gpt-mini')).toBeHidden();
      await detail.getByLabel('qwen/qwen-coder').check();
      await picture(page, `models-choose-${String(size.width)}`);
      expect(await sideways(page)).toBeLessThanOrEqual(0);
      await detail.getByRole('button', { name: 'Save 1 model' }).click();
      await expect(detail.getByText('openrouter/qwen/qwen-coder')).toBeVisible();
      await expect(page.getByText('OpenRouter is ready')).toBeVisible();
      await expect(detail.getByText('anima gateway setup opencode')).toBeVisible();
      await picture(page, `models-done-${String(size.width)}`);
      expect(await sideways(page)).toBeLessThanOrEqual(0);
    });
  });
}
