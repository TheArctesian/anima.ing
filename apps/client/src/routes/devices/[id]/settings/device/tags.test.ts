// @vitest-environment jsdom
import { expect, it } from 'vitest';
import { settle, show } from '../../harness/page.harness';
import { answers, device } from '../../page.fixture.svelte';

it('DEV-010, D17: a tag is added with Enter or a comma, trimmed and once, removed with Backspace, and each change is saved and announced', async () => {
  const hubAnswers: Record<string, unknown> = answers({ Device: { device: device({ tags: [] }) } });
  const stores = (tags: string[]): void => { hubAnswers['UpdateDevice'] = { updateDevice: device({ tags }) }; };
  const fake = await show(hubAnswers, '?tab=settings');
  const input = document.querySelector<HTMLInputElement>('.tags input');
  if (input === null) throw new Error('no tags input');
  const saved = () => fake.requests.filter((request) => request.operation === 'UpdateDevice').map((request) => request.variables['input']);
  const announced = () => document.querySelector('.tags [aria-live="polite"]')?.textContent;
  const press = (key: string, text: string): void => {
    input.value = text;
    input.dispatchEvent(new Event('input', { bubbles: true }));
    input.dispatchEvent(new KeyboardEvent('keydown', { key, bubbles: true, cancelable: true }));
  };

  stores(['lab']);
  press('Enter', ' lab ');
  await settle();
  expect(announced()).toBe('Added tag lab');
  expect(saved()).toEqual([{ tags: ['lab'] }]);

  stores(['lab', 'edge']);
  press(',', 'edge');
  await settle();
  expect(saved().at(-1)).toEqual({ tags: ['lab', 'edge'] });

  press('Enter', 'lab');
  await settle();
  expect(saved()).toHaveLength(2);

  stores(['lab']);
  press('Backspace', '');
  await settle();
  expect(announced()).toBe('Removed tag edge');
  expect(saved().at(-1)).toEqual({ tags: ['lab'] });
});
