// @vitest-environment jsdom
import { flushSync, mount, unmount } from 'svelte';
import { afterEach, expect, it, vi } from 'vitest';
import DefaultsSection from './DefaultsSection.svelte';
import { failure, fakeHub, ok, settled, STORED } from './defaults.fixture';

const mocks = vi.hoisted(() => ({ hub: undefined as unknown }));

vi.mock('$lib/hub/context', () => ({ useHub: () => mocks.hub }));
vi.mock('motion', async (importOriginal) => ({
  ...(await importOriginal<typeof import('motion')>()),
  animate: (await import('$lib/motion/engine.fixture')).fakeRun,
}));

let app: ReturnType<typeof mount> | undefined;
let hub: ReturnType<typeof fakeHub>;

afterEach(async () => {
  if (app !== undefined) await unmount(app);
  app = undefined;
  document.body.replaceChildren();
});

async function open(answers: Parameters<typeof fakeHub>[0]): Promise<HTMLElement> {
  hub = fakeHub(answers);
  mocks.hub = hub.hub;
  const target = document.createElement('div');
  document.body.append(target);
  app = mount(DefaultsSection, { target });
  flushSync();
  await settled();
  return target;
}

const LABELS = ['Check every', 'Tries before Down', 'Wait between tries', 'Slow above'];

function field(target: HTMLElement, label: string): HTMLInputElement {
  const found = [...target.querySelectorAll('label')].find((each) => each.textContent === label)?.control;
  if (found === null || found === undefined) throw new Error(`no field ${label}`);
  return found as HTMLInputElement;
}

function values(target: HTMLElement): string[] {
  return LABELS.map((label) => field(target, label).value);
}

function typeInto(input: HTMLInputElement, value: string): void {
  input.value = value;
  input.dispatchEvent(new Event('input', { bubbles: true }));
  flushSync();
}

function save(target: HTMLElement): HTMLButtonElement {
  const found = target.querySelector<HTMLButtonElement>('button[type="submit"]');
  if (found === null) throw new Error('no save');
  return found;
}

function problems(target: HTMLElement): string[] {
  return [...target.querySelectorAll('.problem')].map((each) => each.textContent);
}

const SAVED = { intervalSeconds: 300, retries: 2, retryIntervalSeconds: 30, degradedThresholdMs: 4000 };

it('D-26: the section shows the four stored defaults, each with its bounds', async () => {
  const target = await open({ CheckDefaults: ok({ checkDefaults: STORED }) });
  expect(values(target)).toEqual(['120', '5', '45', '2500']);
  expect([...target.querySelectorAll('.hint')].map((each) => each.textContent)).toEqual(
    [
      'How often a new check runs. 10 s to 24 h.',
      'Failures in a row before the device shows Down. 0 to 10.',
      'After a failure, how long until the next try. 5 s to 1 h.',
      'A slower answer marks the check Degraded. 1 ms to 10 min.',
    ],
  );
});

it('D-26: one Save sends all four values as numbers and then shows the values the hub returns', async () => {
  const target = await open({ CheckDefaults: ok({ checkDefaults: STORED }), SetCheckDefaults: ok({ setCheckDefaults: SAVED }) });
  typeInto(field(target, 'Check every'), '240');
  typeInto(field(target, 'Tries before Down'), '2');
  save(target).click();
  await settled();
  expect(hub.sent.filter((each) => each.operation === 'SetCheckDefaults')).toEqual([
    { operation: 'SetCheckDefaults', variables: { input: { intervalSeconds: 240, retries: 2, retryIntervalSeconds: 45, degradedThresholdMs: 2500 } } },
  ]);
  expect(values(target)).toEqual(['300', '2', '30', '4000']);
  expect(save(target).getAttribute('aria-disabled')).toBe('true');
});

it.each([
  ['Check every', '9', 'Enter an interval in seconds from 10 to 86400.'],
  ['Check every', '86401', 'Enter an interval in seconds from 10 to 86400.'],
  ['Tries before Down', '11', 'Enter the retries from 0 to 10.'],
  ['Wait between tries', '4', 'Enter a retry interval in seconds from 5 to 3600.'],
  ['Slow above', '0', 'Enter a threshold in ms from 1 to 600000.'],
  ['Slow above', 'abc', 'Enter a threshold in ms from 1 to 600000.'],
])('CHK-008: %s = %s is refused beside its input and nothing is sent', async (label, text, message) => {
  const target = await open({ CheckDefaults: ok({ checkDefaults: STORED }), SetCheckDefaults: ok({ setCheckDefaults: SAVED }) });
  const input = field(target, label);
  typeInto(input, text);
  save(target).click();
  await settled();
  expect(hub.sent.map((each) => each.operation)).toEqual(['CheckDefaults']);
  expect(input.getAttribute('aria-invalid')).toBe('true');
  const described = (input.getAttribute('aria-describedby') ?? '').split(' ').map((each) => document.getElementById(each)?.textContent);
  expect(described).toContain(message);
  expect(problems(target).filter((each) => each !== '')).toEqual([message]);
});

it('CHK-008: the lower and upper bounds themselves are sent', async () => {
  const target = await open({ CheckDefaults: ok({ checkDefaults: STORED }), SetCheckDefaults: ok({ setCheckDefaults: SAVED }) });
  typeInto(field(target, 'Check every'), '10');
  typeInto(field(target, 'Tries before Down'), '0');
  typeInto(field(target, 'Wait between tries'), '3600');
  typeInto(field(target, 'Slow above'), '600000');
  save(target).click();
  await settled();
  expect(hub.sent.at(-1)?.variables).toEqual({ input: { intervalSeconds: 10, retries: 0, retryIntervalSeconds: 3600, degradedThresholdMs: 600000 } });
});

it('D-26, LOG-007: a failed save shows a fixed message, never the hub text, and keeps the input', async () => {
  const target = await open({ CheckDefaults: ok({ checkDefaults: STORED }), SetCheckDefaults: failure('INTERNAL') });
  typeInto(field(target, 'Check every'), '240');
  save(target).click();
  await settled();
  expect(target.textContent).toContain('Could not save the defaults.');
  expect(target.textContent).not.toContain('secret hub text');
  expect(values(target)).toEqual(['240', '5', '45', '2500']);
  expect(save(target).getAttribute('aria-disabled')).toBe('false');
});

it('SET-005: Save changes keeps focus while busy, sends once and becomes clean after success', async () => {
  let release: (result: ReturnType<typeof ok>) => void = () => undefined;
  const answer = new Promise<ReturnType<typeof ok>>((resolve) => {
    release = resolve;
  });
  const target = await open({ CheckDefaults: ok({ checkDefaults: STORED }), SetCheckDefaults: answer });
  typeInto(field(target, 'Check every'), '240');
  const button = save(target);
  const label = button.textContent;
  button.click();
  flushSync();
  expect(button.getAttribute('aria-disabled')).toBe('true');
  expect(button.disabled).toBe(false);
  expect(button.textContent).toBe(label);
  button.click();
  await settled();
  expect(hub.sent.filter((each) => each.operation === 'SetCheckDefaults')).toHaveLength(1);
  release(ok({ setCheckDefaults: SAVED }));
  await settled();
  expect(button.getAttribute('aria-disabled')).toBe('true');
});

it('D-26: a failed save frees Save for the next try', async () => {
  const target = await open({ CheckDefaults: ok({ checkDefaults: STORED }), SetCheckDefaults: failure('unreachable') });
  typeInto(field(target, 'Check every'), '240');
  save(target).click();
  await settled();
  save(target).click();
  await settled();
  expect(hub.sent.filter((each) => each.operation === 'SetCheckDefaults')).toHaveLength(2);
});

it('MOT-007: the loading placeholder has the same rows, hints and message lines as the loaded section', async () => {
  const shape = (target: HTMLElement) => [...target.querySelectorAll('form > *')].map((each) => `${each.tagName}.${each.className}`);
  let release: (result: ReturnType<typeof ok>) => void = () => undefined;
  const answer = new Promise<ReturnType<typeof ok>>((resolve) => {
    release = resolve;
  });
  const target = await open({ CheckDefaults: answer });
  const before = shape(target);
  expect(values(target)).toEqual(['', '', '', '']);
  expect(LABELS.every((label) => field(target, label).disabled)).toBe(true);
  expect(save(target).getAttribute('aria-disabled')).toBe('true');
  release(ok({ checkDefaults: STORED }));
  await settled();
  expect(shape(target)).toEqual(before);
  expect(field(target, 'Check every').disabled).toBe(false);
});

function retryButton(target: HTMLElement): HTMLButtonElement {
  const found = target.querySelector<HTMLButtonElement>('[data-retry]');
  if (found === null) throw new Error('no Retry');
  return found;
}

it('D-26: a failed load shows a fixed message with Retry, and Retry loads the values', async () => {
  const answers: Parameters<typeof fakeHub>[0] = { CheckDefaults: failure('unreachable') };
  const target = await open(answers);
  expect(target.querySelector('.message')?.textContent).toBe('Could not load the defaults.');
  expect(target.textContent).not.toContain('secret hub text');
  expect(save(target).getAttribute('aria-disabled')).toBe('true');
  answers.CheckDefaults = ok({ checkDefaults: STORED });
  retryButton(target).click();
  await settled();
  expect(values(target)).toEqual(['120', '5', '45', '2500']);
  expect(target.querySelector('.message')?.textContent).toBe('');
});

it('MOT-007, MV-005: the note block has the same rows when idle, failed, retrying and after a save failure', async () => {
  let release: (result: ReturnType<typeof failure>) => void = () => undefined;
  const answers: Parameters<typeof fakeHub>[0] = { CheckDefaults: failure('unreachable') };
  const target = await open(answers);
  const shape = () => [...(target.querySelector('.note-block')?.children ?? [])].map((each) => `${each.tagName}.${each.classList[0] ?? ''}`);
  const failed = shape();
  answers.CheckDefaults = new Promise((resolve) => {
    release = resolve;
  });
  retryButton(target).click();
  flushSync();
  expect(shape()).toEqual(failed);
  release(failure('unreachable'));
  await settled();
  expect(shape()).toEqual(failed);
  answers.CheckDefaults = ok({ checkDefaults: STORED });
  retryButton(target).click();
  await settled();
  expect(shape()).toEqual(failed);
});

it('UI-015: Retry stays mounted and aria-disabled while it retries, and keeps focus', async () => {
  let release: (result: ReturnType<typeof failure>) => void = () => undefined;
  const answers: Parameters<typeof fakeHub>[0] = { CheckDefaults: failure('unreachable') };
  const target = await open(answers);
  const button = retryButton(target);
  const label = button.textContent;
  answers.CheckDefaults = new Promise((resolve) => {
    release = resolve;
  });
  button.focus();
  button.click();
  flushSync();
  expect(document.activeElement).toBe(button);
  expect(button.getAttribute('aria-disabled')).toBe('true');
  expect(button.disabled).toBe(false);
  expect(button.textContent).toBe(label);
  button.click();
  await settled();
  expect(hub.sent.filter((each) => each.operation === 'CheckDefaults')).toHaveLength(2);
  release(failure('unreachable'));
  await settled();
  expect(document.activeElement).toBe(button);
  expect(button.getAttribute('aria-disabled')).toBe('false');
});

it('UI-015: when Retry succeeds focus moves to the first field, never to the page', async () => {
  const answers: Parameters<typeof fakeHub>[0] = { CheckDefaults: failure('unreachable') };
  const target = await open(answers);
  answers.CheckDefaults = ok({ checkDefaults: STORED });
  retryButton(target).focus();
  retryButton(target).click();
  await settled();
  await settled();
  expect(document.activeElement).toBe(field(target, 'Check every'));
});


it('SET-005: unchanged defaults cannot be saved, including after reverting an edit', async () => {
  const target = await open({ CheckDefaults: ok({ checkDefaults: STORED }) });
  expect(save(target).getAttribute('aria-disabled')).toBe('true');
  target.querySelector('form')?.dispatchEvent(new Event('submit', { bubbles: true, cancelable: true }));
  await settled();
  expect(hub.sent.map((each) => each.operation)).toEqual(['CheckDefaults']);
  typeInto(field(target, 'Check every'), '240');
  expect(save(target).getAttribute('aria-disabled')).toBe('false');
  typeInto(field(target, 'Check every'), '120');
  expect(save(target).getAttribute('aria-disabled')).toBe('true');
});
