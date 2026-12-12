import { expect, it } from 'vitest';
import type { HubCalls, HubRepository, ModelHubScope, ModelHubSort } from '../api';
import { HubStore, shortCount } from '../store.svelte';

function repository(name: string, featured = false, approved = true): HubRepository {
  return {
    repository: name,
    organisation: name.split('/')[0] ?? '',
    approved,
    featured,
    formats: ['GGUF'],
    downloads: 9_000_000,
    likes: 6100,
    task: 'text-generation',
    baseModel: null,
    licence: 'apache-2.0',
    createdAt: null,
  };
}

function fake(community = false) {
  const asked: [string, ModelHubScope, ModelHubSort, number][] = [];
  const added: string[] = [];
  const calls: HubCalls = {
    search: async (text, scope, sort, first) => {
      asked.push([text, scope, sort, first]);
      return {
        ok: true,
        value: {
          repositories: [repository('unsloth/Other-GGUF'), repository('unsloth/Qwen-GGUF', true), repository('someone/X-GGUF', false, false)],
          readAt: '2026-12-05T12:00:00Z',
          organisationsLeftOut: 0,
        },
      };
    },
    settings: async () => ({ ok: true, value: { featured: ['unsloth/Qwen-GGUF', 'unsloth/No-result-GGUF'], community, inLibrary: { 'unsloth/qwen-gguf': 'qwen' } } }),
    sourcePolicy: async () => ({ ok: true, value: { organisations: ['unsloth'], publisherApproval: 'BY_HAND' } }),
    setCommunity: async (on) => (community ? { ok: true, value: on } : { ok: false, error: { message: 'Only a person turns it on.' } as never }),
    add: async (name, untrusted) => {
      added.push(untrusted ? `${name} (untrusted)` : name);
      return { ok: true, value: 'other' };
    },
  };
  return { calls, asked, added };
}

it('H94: sends scope, sort and limit and keeps provider ordering distinct from curation', async () => {
  const { calls, asked } = fake(true);
  const store = new HubStore(calls);
  store.text = '  qwen ';
  store.sort = 'LIKES';
  store.first = 13;
  await store.load();
  expect(store.settings.community).toBe(true);
  expect(asked).toEqual([['qwen', 'APPROVED', 'LIKES', 13]]);
  expect(store.settings.featured).toEqual(['unsloth/Qwen-GGUF', 'unsloth/No-result-GGUF']);
  expect(store.results.map((each) => each.repository)).toEqual(['unsloth/Other-GGUF', 'unsloth/Qwen-GGUF', 'someone/X-GGUF']);
  expect([store.selected, store.modelOf('unsloth/Qwen-GGUF'), store.modelOf('unsloth/Other-GGUF')]).toEqual(['unsloth/Other-GGUF', 'qwen', null]);
});

it('LIBM-004: an added repository is then in the library under the name of its model', async () => {
  const { calls, added } = fake();
  const store = new HubStore(calls);
  await store.load();
  expect(await store.add('unsloth/Other-GGUF')).toBe('other');
  expect([added, store.modelOf('unsloth/Other-GGUF')]).toEqual([['unsloth/Other-GGUF'], 'other']);
});

it('LIBM-004: a repository of an untrusted organisation is sent with the confirm of the person', async () => {
  const { calls, added } = fake();
  const store = new HubStore(calls);
  await store.load();
  await store.add('someone/X-GGUF', true);
  expect(added).toEqual(['someone/X-GGUF (untrusted)']);
});

it('D-23: a refused change of the community search keeps the setting and says why', async () => {
  const store = new HubStore(fake(false).calls);
  await store.load();
  expect(await store.setCommunity(true)).toBe(false);
  expect([store.settings.community, store.communityProblem]).toEqual([false, 'Only a person turns it on.']);
  expect(store.refusal).toBe('');
});

it('turning the community search off sends a community search back to the approved organisations', async () => {
  const { calls, asked } = fake(true);
  const store = new HubStore(calls);
  await store.load();
  store.scope = 'COMMUNITY';
  await store.setCommunity(false);
  expect(store.scope).toBe('APPROVED');
  expect(asked.at(-1)?.[1]).toBe('APPROVED');
});

it('counts are short', () => {
  expect([shortCount(8_965_700), shortCount(6139), shortCount(300)]).toEqual(['9.0M', '6.1K', '300']);
});
