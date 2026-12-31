// @vitest-environment jsdom
import { expect, it } from 'vitest';
import { LOAD_SENTENCE, SAVE_SENTENCE } from '$lib/devices/form/policy/draft.svelte';
import { LIMIT_SENTENCE } from '$lib/devices/form/policy/policy';
import { button, settle, show } from '../../harness/page.harness';
import { ID, answers } from '../../page.fixture.svelte';

const LOADED = { DevicePolicy: { device: { sessionLimit: 5 } } };
const DOWN = { code: 'UNAVAILABLE', message: 'secret hub text' };

function limit(): HTMLInputElement {
  const found = document.getElementById('device-policy-sessionLimit');
  if (!(found instanceof HTMLInputElement)) throw new Error('no session limit');
  return found;
}

const message = () => document.getElementById('device-policy-message')?.textContent ?? '';

async function enter(text: string): Promise<void> {
  limit().value = text;
  limit().dispatchEvent(new Event('input', { bubbles: true }));
  limit().dispatchEvent(new FocusEvent('blur'));
  await settle();
}

it('RA-036: the limit is read and saved through its own documents, and an unchanged one sends nothing', async () => {
  const fake = await show(answers({ ...LOADED, SetDevicePolicy: { updateDevice: { sessionLimit: 7 } } }), '?tab=settings');
  const sent = (operation: string) => fake.requests.filter((request) => request.operation === operation);
  expect(sent('DevicePolicy')).toEqual([{ operation: 'DevicePolicy', variables: { id: ID } }]);
  expect(limit().value).toBe('5');

  await enter('5');
  expect(sent('SetDevicePolicy')).toEqual([]);

  await enter('7');
  expect(sent('SetDevicePolicy')).toEqual([{ operation: 'SetDevicePolicy', variables: { id: ID, input: { sessionLimit: 7 } } }]);
  expect(sent('UpdateDevice')).toEqual([]);
});

it('RA-036: 101 and 2.5 are refused with a fixed sentence, and nothing is sent', async () => {
  const fake = await show(answers(LOADED), '?tab=settings');
  for (const text of ['101', '2.5']) {
    await enter(text);
    expect(message()).toContain(LIMIT_SENTENCE);
    expect(limit().getAttribute('aria-invalid')).toBe('true');
  }
  expect(fake.requests.some((request) => request.operation === 'SetDevicePolicy')).toBe(false);
});

it('RA-036: a limit the hub refuses says so without the hub text', async () => {
  await show(answers({ ...LOADED, SetDevicePolicy: DOWN }), '?tab=settings');
  await enter('9');
  expect(message()).toContain(SAVE_SENTENCE);
  expect(document.body.textContent).not.toContain('secret');
});

it('RA-036: a failed load disables the limit and offers Retry, which loads it', async () => {
  const hubAnswers: Record<string, unknown> = answers({ DevicePolicy: DOWN });
  await show(hubAnswers, '?tab=settings');
  expect(message()).toContain(LOAD_SENTENCE);
  expect(document.body.textContent).not.toContain('secret');
  expect(limit().disabled).toBe(true);

  Object.assign(hubAnswers, LOADED);
  button('Retry').click();
  await settle();
  expect([limit().disabled, limit().value, message()]).toEqual([false, '5', '']);
});
