// @vitest-environment jsdom
import { flushSync } from 'svelte';
import { expect, it, vi } from 'vitest';
import { useScreen } from '$lib/code/screen.fixture';
import type { HubResult } from '$lib/hub/hub';
import IntegrationsSection from '../IntegrationsSection.svelte';
import type { ModelProvider } from './services';

const mocks = vi.hoisted(() => ({ hub: undefined as unknown }));

vi.mock('$lib/hub/context', () => ({ useHub: () => mocks.hub }));
vi.mock('$lib/extensions/store.svelte', () => ({ useExtensions: () => ({ isOn: () => false }) }));
vi.mock('motion', async (original) => (await import('$lib/code/screen.fixture')).fakeMotion(original));

const showScreen = useScreen();
const KEY = 'sk-or-only-for-this-test';
const OPENROUTER: ModelProvider = { name: 'openrouter', kind: 'OPENAI_COMPATIBLE', place: 'https://openrouter.ai/api/v1/', models: [], connectedAt: '2027-01-02T09:00:00Z' };

type Variables = Readonly<Record<string, unknown>>;

/** A hub that holds model providers, and refuses each key but one. */
async function open(asked: string, first: readonly ModelProvider[] = []) {
  const held = { providers: [...first], sent: [] as { operation: string; variables: Variables }[] };
  const answers: Readonly<Record<string, (variables: Variables) => unknown>> = {
    Sources: () => ({ sources: [] }), CloudProviders: () => ({ cloudProviders: [] }), CloudAccounts: () => ({ cloudAccounts: [] }), CloudServers: () => ({ cloudServers: [] }), CodeHubAccounts: () => ({ hubAgentAccounts: [] }),
    ModelProviders: () => ({ modelUpstreams: held.providers }),
    ModelProviderCatalogue: ({ search }) => ({ modelUpstreamCatalogue: ['org/Big', 'org/Small'].filter((model) => model.toLowerCase().includes(String(search).toLowerCase())) }),
    ModelProviderConnect: ({ input }) => {
      const { name, kind, place, key } = input as ModelProvider & { key: string };
      if (key !== KEY) return undefined;
      held.providers = [...held.providers, { ...OPENROUTER, name, kind, place }];
      return { connectModelUpstream: { name } };
    },
    ModelProviderOffer: ({ name, models }) => {
      held.providers = held.providers.map((each) => (each.name === name ? { ...each, models: models as string[] } : each));
      return { setModelUpstreamModels: { name } };
    },
    ModelProviderDisconnect: ({ name }) => {
      held.providers = held.providers.filter((each) => each.name !== name);
      return { disconnectModelUpstream: name };
    },
  };
  mocks.hub = {
    request: (document: { definitions: { name?: { value: string } }[] }, variables: Variables): Promise<HubResult<unknown>> => {
      const operation = document.definitions[0]?.name?.value ?? '';
      held.sent.push({ operation, variables });
      const value = answers[operation]?.(variables);
      return Promise.resolve(value === undefined ? { ok: false, error: { code: 'VALIDATION', message: 'The provider refused the key.', fields: [] } } : { ok: true, value });
    },
    subscribe: () => () => undefined,
  };
  showScreen(IntegrationsSection, { id: 'settings-integrations', title: 'Integrations', asked });
  await vi.waitFor(() => { flushSync(); expect(document.querySelector('.detail h3')).not.toBeNull(); });
  return held;
}

const detail = () => document.querySelector('.detail') ?? expect.fail('no detail');
const soon = (check: () => void) => vi.waitFor(() => { flushSync(); check(); });
const of = (sent: readonly { operation: string; variables: Variables }[], operation: string) => sent.filter((each) => each.operation === operation).map(({ variables }) => variables);

function press(words: string, within: ParentNode = detail()): void {
  const button = [...within.querySelectorAll('button')].find((each) => each.textContent.trim() === words) ?? expect.fail(`no button ${words}`);
  button.click();
  flushSync();
}

function fill(label: string, value: string): void {
  const field = [...detail().querySelectorAll('label')].find((each) => each.textContent.trim() === label) ?? expect.fail(`no ${label}`);
  const input = document.getElementById(field.htmlFor) as HTMLInputElement;
  input.value = value;
  input.dispatchEvent(new Event('input', { bubbles: true }));
  flushSync();
}

it('ITG-017 MGW-022: a key connects OpenRouter after the words on where prompts go, and then its models come', async () => {
  const held = await open('model-openrouter');
  expect(detail().textContent).toContain('Prompts for these models go through your hub to OpenRouter');
  fill('API key', 'sk-or-wrong');
  press('Agree and connect');
  await soon(() => expect(detail().querySelector('[role="alert"].failure')?.textContent).toBe('The provider refused the key.'));
  fill('API key', ` ${KEY} `);
  press('Agree and connect');
  await soon(() => expect(detail().textContent).toContain('org/Small'));
  expect(of(held.sent, 'ModelProviderConnect').at(-1)).toEqual({ input: { name: 'openrouter', kind: 'OPENAI_COMPATIBLE', place: 'https://openrouter.ai/api/v1/', key: KEY, agreed: true } });
  expect(document.body.innerHTML).not.toContain(KEY);
  const box = [...detail().querySelectorAll('label')].find((each) => each.textContent === 'org/Big') ?? expect.fail('no model');
  box.click();
  flushSync();
  press('Save 1 model');
  await soon(() => expect(detail().textContent).toContain('openrouter/org/Big'));
  expect(of(held.sent, 'ModelProviderOffer')).toEqual([{ name: 'openrouter', models: ['org/Big'] }]);
  expect(detail().textContent).toContain('anima gateway setup opencode');
});

it('ITG-017: Foundry asks for its resource, and a model that no list has can be typed', async () => {
  const held = await open('model-foundry', [{ ...OPENROUTER, name: 'foundry', kind: 'FOUNDRY', place: 'my-team' }]);
  await soon(() => expect(detail().textContent).toContain('org/Small'));
  const search = detail().querySelector<HTMLInputElement>('input[type="search"]') ?? expect.fail('no search');
  search.value = 'my-deployment';
  search.dispatchEvent(new Event('input', { bubbles: true }));
  await soon(() => { press('Add my-deployment'); });
  press('Save 1 model');
  await soon(() => expect(of(held.sent, 'ModelProviderOffer')).toEqual([{ name: 'foundry', models: ['my-deployment'] }]));
});

it('ITG-017: Disconnect asks first, and the form comes back', async () => {
  const held = await open('model-openrouter', [{ ...OPENROUTER, models: ['org/Big'] }]);
  press('Disconnect');
  const dialog = document.querySelector('[role="dialog"], [role="alertdialog"]') ?? expect.fail('no question');
  expect(of(held.sent, 'ModelProviderDisconnect')).toEqual([]);
  press('Disconnect', dialog);
  await soon(() => expect(detail().textContent).toContain('Agree and connect'));
  expect(of(held.sent, 'ModelProviderDisconnect')).toEqual([{ name: 'openrouter' }]);
});
