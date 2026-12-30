// @vitest-environment jsdom
import { flushSync, mount, unmount } from 'svelte';
import { afterEach, expect, it } from 'vitest';
import type { AgentTerms, AgentTermsApi } from '$lib/code/terms/api';
import { asking } from '$lib/code/terms/gate.svelte';
import AgentsCard from './AgentsCard.svelte';

let app: ReturnType<typeof mount> | undefined;
afterEach(async () => {
  if (app !== undefined) await unmount(app);
  app = undefined;
  document.body.replaceChildren();
});

async function settled(): Promise<void> {
  await new Promise((resolve) => setTimeout(resolve, 0));
  flushSync();
}

it('shows the verdict, its day and its link, and confirms and withdraws there (BOT-038, THR-233)', async () => {
  let confirmedAt: string | null = null;
  const row = (): AgentTerms => ({
    program: 'codex', vendor: 'OpenAI', verdict: 'restricted', checkedOn: '2026-11-29',
    url: 'https://openai.com/policies/row-terms-of-use/', revision: 'r1', confirmedAt,
  });
  const terms: AgentTermsApi = {
    read: () => Promise.resolve({ ok: true, value: { name: 'studio', rows: [row()] } }),
    answer: (_at, _revision, answer) => {
      confirmedAt = answer === 'confirm' ? '2026-12-27T09:00:00Z' : null;
      return Promise.resolve({ ok: true, value: row() });
    },
  };
  app = mount(AgentsCard, { target: document.body, props: { terms, deviceId: 'd1' } });
  await settled();
  const text = () => document.body.textContent;
  expect(text()).toContain('Restricted by its terms');
  expect(text()).toContain('Not confirmed');
  expect(document.querySelector('a')?.href).toBe('https://openai.com/policies/row-terms-of-use/');

  document.querySelector<HTMLElement>('[aria-label="Confirm Codex"]')?.click();
  await settled();
  expect(asking.question?.place).toBe('studio');
  await asking.question?.answer(true);
  asking.question?.done(true);
  await settled();
  expect(text()).not.toContain('Not confirmed');

  document.querySelector<HTMLElement>('[aria-label="Withdraw Codex"]')?.click();
  await settled();
  expect(text()).toContain('Not confirmed');
});
