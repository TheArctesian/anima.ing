import { flushSync, mount, unmount } from 'svelte';
import { afterEach, expect, it, vi } from 'vitest';
import { latency, preferences } from '$lib/vpn/runtime/preferences';
import Fixture from './Fixture.svelte';
import { changeExit, node, origin, release, trace } from './synthetic';

vi.stubGlobal('ResizeObserver', class { observe = vi.fn(); unobserve = vi.fn(); disconnect = vi.fn(); });
const network = vi.fn(() => { throw new Error('No network'); });
vi.stubGlobal('fetch', network);
vi.stubGlobal('WebSocket', network);
let app: ReturnType<typeof mount> | undefined;

afterEach(async () => {
  release();
  if (app) {
    await unmount(app);
    app = undefined;
  }
  document.body.replaceChildren();
  expect(network).not.toHaveBeenCalled();
  expect(trace).not.toContain('blocked');
});

function click(name: string) {
  const action = [...document.querySelectorAll('button')].find(row => row.textContent.trim() === name);
  if (!action) throw new Error('Missing ' + name);
  action.click();
  flushSync();
  return action;
}

function open(variant = 'sample') {
  app = mount(Fixture, { target: document.body, props: { variant } });
  flushSync();
  click('Profiles');
}

function reopen() {
  click('Nodes');
  expect(document.querySelector('select')).toBeNull();
  click('Profiles');
}

const quick = 'Quick Connect preference';
const measure = 'Measure and select fastest';
function control(label: string) {
  const field = document.querySelector<HTMLSelectElement>('select[aria-label="' + label + '"]');
  if (!field) throw new Error(label);
  return field;
}
function choose(label: string, value: string) {
  const field = control(label);
  field.value = value;
  field.dispatchEvent(new Event('change', { bubbles: true }));
  flushSync();
}
function announced(value: string) {
  return vi.waitFor(() => expect(document.querySelector('[role=status]')?.textContent).toBe(value));
}

it('missing preferred node falls back to an available selection without connecting', () => {
  open('offline');
  expect(control(quick).selectedOptions[0].label).toBe('Saved node offline');
  expect(document.body.textContent).toContain('Quick Connect picks another available node');
  choose(quick, node.fingerprint);
  reopen();
  expect(control(quick).value).toBe(node.fingerprint);
  expect(preferences(origin).quick).toBe(node.fingerprint);
  expect(trace).toEqual([]);
});

it('fastest discards stale latency and saves the fresh measurement', async () => {
  open();
  expect(latency(origin, node.key)).toBe(0);
  click(measure);
  await announced('Workshop · 17 ms');
  reopen();
  expect(control(quick).selectedOptions[0].label).toBe('Fastest measured in the last day');
  expect(preferences(origin).quick).toBe('fastest');
  expect(trace).toEqual(['status', 'offer', 'measure']);
});

it.each([
  ['missing-key', 'Connect this computer to Link first.', ['status']],
  ['unavailable', 'No measurements available.', ['status', 'offer', 'measure']],
] as const)('fastest preserves preference on %s', async (variant, message, expected) => {
  open(variant);
  click(measure);
  await announced(message);
  expect(preferences(origin).quick).toBe(node.fingerprint);
  expect(trace).toEqual(expected);
});

it('measuring serializes probes and clears busy on release', async () => {
  open('paused');
  const button = click(measure);
  await announced('Measuring Workshop');
  expect(button.getAttribute('aria-busy')).toBe('true');
  button.click();
  release();
  await announced('Workshop · 17 ms');
  expect(button.getAttribute('aria-busy')).not.toBe('true');
  expect(trace).toEqual(['status', 'offer', 'measure']);
});

it('locked fixture does not measure', () => {
  open('locked');
  expect(click(measure).getAttribute('aria-disabled')).toBe('true');
  expect(document.body.textContent).toContain('Disconnect to measure latency.');
  expect(trace).toEqual([]);
});

it('node type saves locally and restores Automatic', () => {
  open();
  const label = 'Node type for Workshop';
  choose(label, 'Local server');
  reopen();
  expect(control(label).value).toBe('Local server');
  expect(preferences(origin)['type.workshop']).toBe('Local server');
  choose(label, '');
  reopen();
  expect(control(label).selectedOptions[0].label).toContain('Automatic');
  expect(trace).toEqual([]);
});

it('city persists and filters Nodes by the newly assigned location', () => {
  open();
  const label = 'City for Workshop';
  choose(label, 'ams');
  click('Nodes');
  const input = document.querySelector<HTMLInputElement>('input[type=search]');
  if (!input) throw new Error('Search missing');
  for (const city of ['Paris', 'Amsterdam']) {
    input.value = city;
    input.dispatchEvent(new Event('input', { bubbles: true }));
    flushSync();
    expect(document.body.textContent).toContain(city === 'Paris' ? 'No matching nodes.' : 'Workshop');
  }
  click('Profiles');
  expect(control(label).value).toBe('ams');
  expect(preferences(origin)[node.fingerprint]).toBe('ams');
  expect(trace).toEqual([]);
});

it('trusted backup can be enabled and revoked without route changes', () => {
  open();
  function trust() {
    const checkbox = document.querySelector<HTMLInputElement>('input[type=checkbox][aria-label="Trust Workshop as a backup"]');
    if (!checkbox) throw new Error('Missing checkbox');
    return checkbox;
  }
  for (const checked of [true, false]) {
    trust().click();
    flushSync();
    reopen();
    expect(trust().checked).toBe(checked);
    expect(preferences(origin)['trust.workshop']).toBe(checked ? 'on' : 'off');
  }
  expect(trace).toEqual([]);
});

it('rejects a route operation without invoking any transport', async () => {
  await expect(changeExit('connect', {})).rejects.toThrow('Unsupported');
  expect(trace.pop()).toBe('blocked');
});

it('leaving during a paused sample does not switch the preferred node', async () => {
  open('paused');
  click(measure);
  await announced('Measuring Workshop');
  click('Nodes');
  release();
  await vi.waitFor(() => expect(latency(origin, node.key)).toBe(17));
  click('Profiles');
  expect(control(quick).value).toBe(node.fingerprint);
  expect(preferences(origin).quick).toBe(node.fingerprint);
  expect(trace).toEqual(['status', 'offer', 'measure']);
});
