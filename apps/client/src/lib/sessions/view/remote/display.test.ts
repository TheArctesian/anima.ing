// @vitest-environment jsdom
import { readFileSync } from 'node:fs';
import { flushSync } from 'svelte';
import { compile } from 'svelte/compiler';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { installBlankCanvas } from '../../tunnel/fake/canvas.fixture';
import { FakeTunnelSocket } from '../../tunnel/fake/socket.fixture';
import { RESIZE_SETTLE_MS } from '../display';
import { SETTLE_MS } from '../reconnect/retry';
import { FakeResizeObserver, installBrowserFakes, settle } from '../view.fixture.svelte';
import { centredAt, displayScale } from './fit';
import { connectRemote, remoteFlags, sentOf, showRemote } from './remote.fixture.svelte';

let cleanups: (() => unknown)[] = [];

beforeEach(() => {
  vi.useFakeTimers();
  FakeTunnelSocket.reset();
  remoteFlags.visible = true;
  remoteFlags.focused = true;
  cleanups = [installBlankCanvas(), installBrowserFakes()];
});

afterEach(async () => {
  for (const cleanup of cleanups.reverse()) await cleanup();
  document.body.innerHTML = '';
  vi.useRealTimers();
});

function show(...args: Parameters<typeof showRemote>) {
  const view = showRemote(...args);
  cleanups.push(view.close);
  return view;
}

function withRatio(ratio: number) {
  Object.defineProperty(window, 'devicePixelRatio', { configurable: true, value: ratio });
  cleanups.push(() => Reflect.deleteProperty(window, 'devicePixelRatio'));
}

describe('D-5: RDP follows the pane (RA-004)', () => {
  it('RA-004: the session starts at the pane in device pixels, its DPI and the IANA zone', async () => {
    withRatio(2);
    const { calls } = show('RDP');
    FakeResizeObserver.resize(640.4, 400);
    await Promise.resolve();
    const zone = Intl.DateTimeFormat().resolvedOptions().timeZone;
    expect(calls.startSession).toEqual([['device-1', 'RDP', { widthPx: 1281, heightPx: 800, dpi: 192, timezone: zone }]]);
  });

  it('RA-004: a pane resize sends one size once the pane has settled for 150 ms, at least 640 × 600 and at most 8192', async () => {
    show('RDP');
    const socket = await connectRemote(800, 600);
    FakeResizeObserver.resize(900, 600);
    vi.advanceTimersByTime(RESIZE_SETTLE_MS - 1);
    FakeResizeObserver.resize(20_000, 0.2);
    vi.advanceTimersByTime(RESIZE_SETTLE_MS - 1);
    expect(sentOf(socket, 'size')).toEqual([]);
    vi.advanceTimersByTime(1);
    expect(sentOf(socket, 'size')).toEqual([['8192', '600']]);
    vi.advanceTimersByTime(RESIZE_SETTLE_MS * 4);
    expect(sentOf(socket, 'size')).toHaveLength(1);
  });

  it('D-5: the size the session started with, and a hidden pane (0 × 0), send no size', async () => {
    show('RDP');
    const socket = await connectRemote(800, 600);
    FakeResizeObserver.resize(800, 600);
    FakeResizeObserver.resize(0, 0);
    vi.advanceTimersByTime(RESIZE_SETTLE_MS * 2);
    expect(sentOf(socket, 'size')).toEqual([]);
  });

  it('RA-004: a pane smaller than 640 × 600 starts and resizes the session at a larger size of its shape, shrunk to fit', async () => {
    const { calls, heard } = show('RDP');
    const socket = await connectRemote(320, 200);
    expect(calls.startSession[0]?.[2]).toMatchObject({ widthPx: 960, heightPx: 600 });
    FakeResizeObserver.resize(300, 400);
    vi.advanceTimersByTime(RESIZE_SETTLE_MS);
    expect(sentOf(socket, 'size')).toEqual([['640', '853']]);
    socket.instruction('size', '0', '640', '853');
    socket.sync();
    flushSync();
    expect(heard.clients[0]?.getDisplay().getScale()).toBeCloseTo(300 / 640);
  });

  it('D-5: the RDP display is drawn one remote pixel per device pixel', async () => {
    withRatio(2);
    const { heard } = show('RDP');
    await connectRemote(800, 600);
    expect(heard.clients[0]?.getDisplay().getScale()).toBe(0.5);
  });
});

function fakeResolutionQueries() {
  const listeners: (() => void)[] = [];
  Object.defineProperty(window, 'matchMedia', {
    configurable: true,
    value: () => ({ addEventListener: (_type: string, listener: () => void) => listeners.push(listener), removeEventListener: () => undefined }),
  });
  cleanups.push(() => Reflect.deleteProperty(window, 'matchMedia'));
  return {
    moveTo: (ratio: number) => {
      Object.defineProperty(window, 'devicePixelRatio', { configurable: true, value: ratio });
      for (const listener of listeners.splice(0)) listener();
      flushSync();
    },
  };
}

describe('D-5: a monitor change (devicePixelRatio)', () => {
  it('RA-004: the RDP display rescales, and the pane is sent again in the new device pixels once it settles', async () => {
    withRatio(1);
    const monitor = fakeResolutionQueries();
    const { heard } = show('RDP');
    const socket = await connectRemote(800, 600);
    const display = heard.clients[0]?.getDisplay();
    expect(display?.getScale()).toBe(1);
    monitor.moveTo(2);
    expect(display?.getScale()).toBe(0.5);
    vi.advanceTimersByTime(RESIZE_SETTLE_MS);
    expect(sentOf(socket, 'size')).toEqual([['1600', '1200']]);
    monitor.moveTo(1);
    expect(display?.getScale()).toBe(1);
  });
});

describe('VNC reconnect', () => {
  it('returns to the last confirmed monitor after a retryable VNC drop', async () => {
    const { answers, target } = show('VNC');
    const first = await connectRemote();
    first.instruction('displays', 'all', '10', '21', '32');
    flushSync();
    target.querySelector<HTMLButtonElement>('[aria-label="Display 2"]')?.click();
    first.instruction('displays', '21', '10', '21', '32');
    flushSync();

    answers.endReason = 'TIMEOUT';
    first.closeWith(4002);
    await settle();
    expect(target.textContent).toContain('Reconnecting');
    await vi.advanceTimersByTimeAsync(SETTLE_MS + 300);
    const second = FakeTunnelSocket.latest();
    expect(second).not.toBe(first);
    second.open();
    second.sync();
    second.instruction('displays', 'all', '10', '21', '32');
    await settle();
    expect(sentOf(second, 'display')).toEqual([['21']]);
  });

  it('leaves a refused sign-in for the operator', async () => {
    const { answers, target } = show('VNC');
    const socket = await connectRemote();
    answers.endReason = 'AUTH_FAILED';
    socket.closeWith(1000);
    await settle();
    await vi.advanceTimersByTimeAsync(30000);
    expect(FakeTunnelSocket.made).toEqual([socket]);
    expect(target.textContent).toContain('Reconnect');
    expect(target.textContent).not.toContain('Reconnecting');
  });
});

describe('D-5: VNC fits the display in the pane', () => {
  it('M4-3: offers each VNC monitor and confirms the selected display from the gateway', async () => {
    const { target } = show('VNC');
    const socket = await connectRemote();
    const choices = () => Array.from(target.querySelectorAll<HTMLButtonElement>('[role="group"][aria-label="Displays"] button'));
    expect(choices()).toHaveLength(0);
    expect(target.textContent).toContain('Display layout unavailable');

    socket.instruction('displays', 'all', '10', '21', '32');
    flushSync();
    const [all, , second] = choices();
    if (!all || !second) throw new Error('The VNC display choices were not shown');
    expect(choices().map((button) => button.getAttribute('aria-label'))).toEqual(['All displays', 'Display 1', 'Display 2', 'Display 3']);
    expect(all.getAttribute('aria-pressed')).toBe('true');
    expect(target.textContent).not.toContain('Display layout unavailable');

    second.click();
    flushSync();
    expect(sentOf(socket, 'display')).toEqual([['21']]);
    expect(second.disabled).toBe(true);
    expect(all.getAttribute('aria-pressed')).toBe('true');
    socket.instruction('size', 0, 630, 380);
    socket.sync(2);
    socket.instruction('displays', '21', '10', '21', '32');
    flushSync();
    expect(second.getAttribute('aria-pressed')).toBe('true');
    expect(second.disabled).toBe(false);
    all.click();
    flushSync();
    expect(sentOf(socket, 'display')).toEqual([['21'], ['all']]);
  });

  it('D-5: a pane resize sends no size, and the display scales to fit, recomputed on each change', async () => {
    const { heard } = show('VNC');
    const socket = await connectRemote(800, 600);
    socket.instruction('size', 0, 1600, 1000);
    socket.sync(1);
    flushSync();
    const display = heard.clients[0]?.getDisplay();
    expect(display?.getScale()).toBe(0.5);
    FakeResizeObserver.resize(400, 600);
    flushSync();
    expect(display?.getScale()).toBe(0.25);
    FakeResizeObserver.resize(3200, 2000);
    flushSync();
    expect(display?.getScale()).toBe(1);
    vi.advanceTimersByTime(RESIZE_SETTLE_MS * 4);
    expect(sentOf(socket, 'size')).toEqual([]);
  });
});

describe('displayScale (D-5)', () => {
  it.each([
    ['RDP at ratio 1', 1, { width: 800, height: 600 }, 1],
    ['RDP at ratio 2', 2, { width: 1600, height: 1200 }, 0.5],
    ['RDP at a broken ratio', Number.NaN, { width: 800, height: 600 }, 1],
    ['RDP at ratio 0', 0, { width: 800, height: 600 }, 1],
    ['RDP smaller than the pane (the gateway did not resize yet)', 1, { width: 400, height: 300 }, 1],
  ] as const)('%s is one remote pixel per device pixel', (_name, ratio, remote, expected) => {
    expect(displayScale('RDP', remote, { width: 800, height: 600 }, ratio)).toBe(expected);
  });

  it('RA-004: an RDP remote larger than the pane (the smallest RDP size) shrinks to fit', () => {
    expect(displayScale('RDP', { width: 960, height: 600 }, { width: 320, height: 200 }, 1)).toBeCloseTo(1 / 3);
    expect(displayScale('RDP', { width: 4000, height: 3000 }, { width: 100, height: 100 }, 2)).toBe(0.025);
  });

  it.each([
    ['a larger remote shrinks to the tighter side', { width: 1600, height: 1200 }, { width: 800, height: 900 }, 0.5],
    ['a taller remote shrinks by its height', { width: 1000, height: 2000 }, { width: 1000, height: 500 }, 0.25],
    ['a smaller remote is never upscaled', { width: 640, height: 480 }, { width: 1920, height: 1080 }, 1],
    ['an unknown remote size', { width: 0, height: 0 }, { width: 800, height: 600 }, 1],
    ['a hidden pane', { width: 1600, height: 1200 }, { width: 0, height: 0 }, 1],
    ['a broken pane', { width: 1600, height: 1200 }, { width: Number.NaN, height: 600 }, 1],
  ])('VNC: %s', (_name, remote, pane, expected) => {
    expect(displayScale('VNC', remote, pane, 2)).toBe(expected);
  });

  it.each([
    [1, 1, 1],
    [1.25, 0.8, 1],
    [1.5, 4 / 3, 2],
    [2, 1, 2],
  ])('TRL-032: VNC that fits at ratio %s is drawn at %s, %s device pixels for each remote pixel', (ratio, scale, pixels) => {
    const shown = displayScale('VNC', { width: 1280, height: 800 }, { width: 2560, height: 1600 }, ratio);
    expect(shown).toBeCloseTo(scale);
    expect(shown * ratio).toBeCloseTo(pixels);
  });

  it('TRL-032: VNC in a pane too small for the sharp scale fits as before, and never enlarges', () => {
    const remote = { width: 1280, height: 800 };
    expect(displayScale('VNC', remote, { width: 1000, height: 1000 }, 1.25)).toBe(0.78125);
    expect(displayScale('VNC', remote, { width: 1600, height: 1000 }, 1.5)).toBe(1);
    expect(displayScale('VNC', remote, { width: 640, height: 400 }, 2)).toBe(0.5);
  });

  it.each([
    [1, 100, 50],
    [1.25, 100, 49.6],
    [1.5, 100, 50],
    [2, 100, 50],
    [Number.NaN, 100, 50],
  ])('TRL-032: at ratio %s the picture in the middle starts at %s × %s CSS px, a whole device pixel', (ratio, x, y) => {
    const offset = centredAt({ width: 1200, height: 700 }, { width: 1000, height: 600 }, ratio);
    expect(offset.x).toBeCloseTo(x);
    expect(offset.y).toBeCloseTo(y);
    const device = Number.isNaN(ratio) ? 1 : ratio;
    for (const side of [offset.x, offset.y]) expect(side * device).toBeCloseTo(Math.round(side * device));
  });

  it('TRL-032: a picture as large as the space or larger starts at its start', () => {
    expect(centredAt({ width: 1000, height: 600 }, { width: 1000, height: 700 }, 1.25)).toEqual({ x: 0, y: 0 });
    expect(centredAt({ width: 800, height: 0 }, { width: 1000, height: 600 }, 2)).toEqual({ x: 0, y: 0 });
  });
});

function componentRules(file: string): Map<string, Map<string, string>> {
  const source = readFileSync(new URL(file, import.meta.url), 'utf8');
  const code = (compile(source, { filename: file, css: 'external' }).css?.code ?? '').replaceAll(/\/\*[\s\S]*?\*\//g, '');
  const rules = new Map<string, Map<string, string>>();
  for (const [, selector = '', body = ''] of code.matchAll(/([^{}]+)\{([^{}]*)\}/g)) {
    const declarations = body
      .split(';')
      .map((declaration) => declaration.split(':').map((part) => part.trim()))
      .filter(([property]) => property !== '');
    rules.set(selector.replaceAll(/\.svelte-[\w-]+/g, '').trim(), new Map(declarations.map(([property = '', ...value]) => [property, value.join(':')])));
  }
  return rules;
}

describe('MAT-008: the remote display', () => {
  const MOTION = ['transform', 'translate', 'scale', 'rotate', 'filter', 'backdrop-filter', 'transition', 'animation', 'opacity'];
  const rules = new Map([...componentRules('./RemoteView.svelte'), ...componentRules('./RemoteDisplay.svelte')]);

  it('MAT-008: no rule on the display, the pane or the stage animates, transforms, filters or blurs them', () => {
    for (const selector of ['.display', '.screen', '.pane', '.stage']) {
      const declarations = [...(rules.get(selector)?.keys() ?? [])];
      expect(declarations, selector).not.toEqual([]);
      for (const property of MOTION) expect(declarations, `${selector} ${property}`).not.toContain(property);
    }
  });

  it('MAT-008: a scaled VNC display has no transition, filter or animation, and nothing lies over it', async () => {
    const { target, heard } = show('VNC');
    const socket = await connectRemote(800, 600);
    socket.instruction('size', 0, 1600, 1200);
    socket.sync(1);
    flushSync();
    expect(heard.clients[0]?.getDisplay().getScale()).toBe(0.5);
    const element = heard.clients[0]?.getDisplay().getElement();
    if (element === undefined) throw new Error('no display');
    for (const node of [element, ...element.querySelectorAll<HTMLElement>('*')]) {
      for (const property of ['transition', 'filter', 'backdrop-filter', 'animation']) expect(node.style.getPropertyValue(property), property).toBe('');
    }
    const stage = target.querySelector('[data-display]')?.closest('.pane')?.parentElement;
    expect(stage?.children).toHaveLength(1);
  });
});
