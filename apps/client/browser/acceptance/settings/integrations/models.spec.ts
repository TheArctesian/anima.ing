import type { Page } from '@playwright/test';
import { section } from '../../../gallery/steps';
import { expect, test } from '../../../test-hub';
import { expectNoSideScroll, openIntegrations, picture, tile, WIDTHS } from './steps';

// ITG-017: from the open page with nothing connected to the models of a provider in the programs of the person.
test.use({ signedIn: true, reducedMotion: 'reduce' });

interface Provider { readonly name: string; readonly kind: string; readonly place: string; readonly models: readonly string[]; readonly connectedAt: string }
const MODELS = ['anthropic/claude-sonnet', 'cognitivecomputations/dolphin-mistral-24b-venice-edition', 'openai/gpt-mini', 'qwen/qwen-coder', 'qwen/qwen-max'];

async function open(page: Page) {
  const held = { providers: [] as Provider[] };
  await openIntegrations(page, {
    Sources: { sources: [] }, CloudProviders: { cloudProviders: [] }, CloudAccounts: { cloudAccounts: [] }, CloudServers: { cloudServers: [] }, CodeHubAccounts: { hubAgentAccounts: [] },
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
  });
}

for (const size of WIDTHS) {
  test.describe(`at ${String(size.width)} px`, () => {
    test.use({ viewport: size });

    test('ITG-017: OpenRouter takes one key, then the person chooses its models', async ({ page }) => {
      await open(page);
      const first = tile(page, 'OpenRouter');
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
      const detail = section(page, 'OpenRouter');
      await detail.getByRole('searchbox').fill('qwen');
      await expect(detail.getByText('openai/gpt-mini')).toBeHidden();
      await detail.getByLabel('qwen/qwen-coder').check();
      await picture(page, `models-choose-${String(size.width)}`);
      await expectNoSideScroll(page);
      await detail.getByRole('button', { name: 'Save 1 model' }).click();
      await expect(detail.getByText('openrouter/qwen/qwen-coder')).toBeVisible();
      await expect(page.getByText('OpenRouter is ready')).toBeVisible();
      await expect(detail.getByText('anima gateway setup opencode')).toBeVisible();
      await picture(page, `models-done-${String(size.width)}`);
      await expectNoSideScroll(page);
    });
  });
}
