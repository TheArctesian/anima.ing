// @vitest-environment jsdom
import { flushSync, mount, unmount } from 'svelte';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import type { SessionRoute } from '../../../quality/api';
import { UNKNOWN_QUALITY } from '../../../tunnel/quality/meter';
import type { QualityFeed } from '../../../tunnel/quality/watch';
import { installBrowserFakes } from '../../view.fixture.svelte';
import QualityNotice from './QualityNotice.svelte';
import { SessionQuality } from './quality.svelte';
import { BAD_SECONDS_IN_A_ROW, WARM_UP_SECONDS } from './unstable';

const route: SessionRoute = { path: 'RELAYED', relay: '<b>test</b>', network: 'VPN', deviceId: undefined, deviceRoundTripMs: undefined };
let app: ReturnType<typeof mount>;
let restore: () => void;

beforeEach(() => { restore = installBrowserFakes(); });
afterEach(async () => {
  await unmount(app);
  restore();
  document.body.replaceChildren();
});

function show() {
  const quality = new SessionQuality();
  app = mount(QualityNotice, { target: document.body, props: { quality } });
  flushSync();
  return quality;
}

function button(label: string) {
  const item = [...document.querySelectorAll('button')].find(node => node.textContent.trim() === label || node.getAttribute('aria-label') === label);
  if (!item) throw new Error('Missing button ' + label);
  return item;
}

function unstable(quality: SessionQuality, canSwitch: boolean) {
  const numbers = { ...UNKNOWN_QUALITY, gatewayRoundTripMs: canSwitch ? 32 : undefined };
  const preset = vi.fn<QualityFeed['preset']>();
  const feed: QualityFeed = {
    numbers: () => numbers,
    preset,
    listen: listener => {
      for (let i = 0; i < WARM_UP_SECONDS + BAD_SECONDS_IN_A_ROW; i += 1) {
        listener(numbers, { hubRoundTripMs: 250, frames: 1, dropped: 0, bytes: 1000 });
      }
      return () => undefined;
    },
  };
  const stop = quality.follow({ sessionId: 'fixture', tunnel: { quality: feed } }, undefined);
  flushSync();
  return { preset, stop };
}

it('TRL-005: relay checks follow the current network and stay closed after dismissal', () => {
  const quality = show();
  quality.route = { ...route, path: 'DIRECT' };
  flushSync();
  expect(document.querySelector('[role="status"]')).toBeNull();
  quality.route = route;
  flushSync();
  const notice = document.querySelector('[role="status"]');
  expect(notice?.textContent).toContain(route.relay);
  expect(notice?.querySelector('b')).toBeNull();
  const trigger = button('What to check');
  expect(trigger.getAttribute('aria-expanded')).toBe('false');
  trigger.click();
  flushSync();
  expect(trigger.getAttribute('aria-expanded')).toBe('true');
  const checks = document.getElementById(trigger.getAttribute('aria-controls') ?? '');
  expect(checks?.getAttribute('aria-label')).toBe('What to check');
  expect(checks?.querySelectorAll('li')).toHaveLength(4);
  expect(checks?.textContent).toContain('100.64.0.0/10');
  quality.route = { ...route, network: 'LINK' };
  flushSync();
  expect(checks?.textContent).toContain('UDP traffic of the link');
  expect(checks?.textContent).not.toContain('100.64.0.0/10');
  button('Dismiss message').click();
  flushSync();
  quality.route = { ...route, relay: 'new' };
  flushSync();
  expect(document.querySelector('[role="status"]')).toBeNull();
  expect(document.querySelector('button')).toBeNull();
});

it('RA-070: switching a supported session to Low consumes the warning and preserves the relay notice', () => {
  const quality = show();
  quality.follow({ sessionId: 'fixture', tunnel: {} }, undefined)();
  quality.route = route;
  const { preset, stop } = unstable(quality, true);
  try {
    expect(document.querySelector('[role="status"]')?.textContent).toContain('connection is unstable');
    button('Use Low').click();
    flushSync();
    expect(preset).toHaveBeenCalledExactlyOnceWith('low');
    expect(quality.atLow).toBe(true);
    expect(document.body.textContent).not.toContain('Use Low');
    expect(document.querySelector('[role="status"]')?.textContent).toContain('through the relay');
    expect(button('What to check').getAttribute('aria-expanded')).toBe('false');
  } finally {
    stop();
  }
});

it('RA-070: an unsupported session can dismiss the warning without a preset request', () => {
  const quality = show();
  const { preset, stop } = unstable(quality, false);
  try {
    expect(document.querySelector('[role="status"]')?.textContent).toContain('connection is unstable');
    expect(document.body.textContent).not.toContain('Use Low');
    button('Dismiss message').click();
    flushSync();
    expect(document.querySelector('[role="status"]')).toBeNull();
    expect(preset).not.toHaveBeenCalled();
  } finally {
    stop();
  }
});
