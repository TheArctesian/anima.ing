import { expect, it } from 'vitest';
import { modelRows } from '../list';
import { type ModelProvider, nameFor, knownProvider } from './known';

const provider = (name: string, more: Partial<ModelProvider> = {}): ModelProvider => ({ name, kind: 'OPENAI_COMPATIBLE', place: 'https://openrouter.ai/api/v1/', models: [], connectedAt: '2027-01-02T09:00:00Z', ...more });
const service = (key: string) => knownProvider(key) ?? expect.fail(`no ${key}`);

it('ITG-017: each provider stands in the row of its service, and the row counts the chosen models', () => {
  const rows = modelRows([
    provider('openrouter', { models: ['a', 'b'] }),
    provider('openrouter-2'),
    provider('deepinfra', { place: 'https://api.deepinfra.com/v1/openai/', models: ['c'] }),
    provider('work', { kind: 'BEDROCK', place: 'us-east-1' }),
  ]);
  expect(rows.map(({ key, standing, line }) => [key, standing, line])).toEqual([
    ['openrouter', 'connected', '2 accounts, 2 models'],
    ['anthropic', 'off', 'For your coding programs'],
    ['bedrock', 'connected', 'No models chosen yet'],
    ['foundry', 'off', 'For your coding programs'],
    ['other', 'connected', '1 model'],
  ]);
  expect(modelRows(null).every(({ standing }) => standing === 'unknown')).toBe(true);
});

it('ITG-017: the name of a provider is short, free and one that the hub takes', () => {
  const other = service('other');
  expect(nameFor(service('openrouter'), '', ['openrouter', 'openrouter-2'])).toBe('openrouter-3');
  expect(nameFor(other, 'https://api.deepinfra.com/v1/openai', [])).toBe('deepinfra');
  for (const place of ['', 'not an address', 'https://[2001:db8::1]/v1', `https://${'a'.repeat(60)}.example/v1`, 'https://--x--.example/v1']) {
    expect(nameFor(other, place, [nameFor(other, place, [])]), place).toMatch(/^[a-z0-9]([a-z0-9-]{0,30}[a-z0-9])?$/);
  }
});
