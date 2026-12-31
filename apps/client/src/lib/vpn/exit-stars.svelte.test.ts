// @vitest-environment jsdom
import { flushSync, mount, unmount } from 'svelte';
import { afterEach, expect, it, vi } from 'vitest';
import ExitGlobe from './exits/ExitGlobe.svelte';

const zoomBy = vi.hoisted(() => vi.fn());
vi.mock('$lib/devices/atlas/map/globe', () => ({
  Globe: class {
    observe = vi.fn();
    dispose = vi.fn();
    zoomBy = zoomBy;
  },
}));

let app: ReturnType<typeof mount> | undefined;
afterEach(async () => {
  if (app) await unmount(app);
  app = undefined;
  delete document.documentElement.dataset.palette;
  delete document.documentElement.dataset.theme;
  vi.unstubAllGlobals();
  vi.clearAllMocks();
});

// Record the actual draw commands, without requiring a GPU or comparing rasterized pixels.
function drawing() {
  const colors = new Set<string>();
  const points: number[] = [];
  return {
    colors, points, fillStyle: '', scale: vi.fn(), translate: vi.fn(), rotate: vi.fn(),
    createRadialGradient: () => ({ addColorStop: vi.fn() }),
    fillRect(x: number, y: number, width: number, height: number) {
      if (typeof this.fillStyle !== 'string') return;
      colors.add(this.fillStyle);
      points.push(x, y, width, height);
    },
  };
}

async function show() {
  vi.stubGlobal('devicePixelRatio', 3);
  vi.stubGlobal('WebGL2RenderingContext', vi.fn());
  const observers = new Map<Element, () => void>();
  vi.stubGlobal('ResizeObserver', class {
    constructor(private draw: () => void) {}
    observe(element: Element) { observers.set(element, this.draw); }
    disconnect() {
      for (const [element, draw] of observers) if (draw === this.draw) observers.delete(element);
    }
  });
  const props = $state({ stars: true, locations: [], counts: {}, selected: undefined, active: undefined, choose: vi.fn() });
  app = mount(ExitGlobe, { target: document.body, props });
  flushSync();
  await vi.dynamicImportSettled();
  const canvas = document.querySelector('canvas');
  if (!canvas) throw new Error('Missing star field');
  const context = drawing();
  const getContext = vi.fn((): typeof context | null => context);
  Object.defineProperty(canvas, 'getContext', { value: getContext });
  canvas.style.setProperty('--accent', '#123456');
  canvas.style.setProperty('--text', '#abcdef');
  const resize = (width: number, height: number) => {
    Object.defineProperties(canvas, {
      clientWidth: { configurable: true, value: width },
      clientHeight: { configurable: true, value: height },
    });
    observers.get(canvas)?.();
  };
  return { canvas, context, getContext, resize, props, observers };
}

it('paints a decorative sky, skips collapsed panels and caps the backing store on large displays', async () => {
  const { canvas, context, resize } = await show();
  expect(canvas.getAttribute('aria-hidden')).toBe('true');
  resize(0, 800);
  expect(context.points).toHaveLength(0);
  resize(1280, 800);
  expect([canvas.width, canvas.height]).toEqual([2560, 1600]);
  expect(context.scale).toHaveBeenCalledWith(2, 2);
  expect(context.points.length).toBeGreaterThan(0);
  expect(context.points.every(Number.isFinite)).toBe(true);
  context.scale.mockClear();
  resize(8192, 4096);
  expect([canvas.width, canvas.height]).toEqual([4096, 2048]);
  expect(context.scale).toHaveBeenNthCalledWith(1, 0.5, 0.5);
});

it('recolors the same stars on palette and theme changes and stops painting when hidden', async () => {
  const { canvas, context, resize, props, observers } = await show();
  resize(360, 640);
  const original = [...context.points];
  expect(context.colors).toEqual(new Set(['#123456', '#abcdef']));
  for (const key of ['palette', 'theme']) {
    context.colors.clear();
    context.points.length = 0;
    canvas.style.setProperty('--accent', key === 'palette' ? '#fedcba' : '#987654');
    document.documentElement.dataset[key] = key === 'palette' ? 'ocean' : 'dark';
    await Promise.resolve();
    expect(context.points).toEqual(original);
    expect(context.colors).toEqual(new Set([canvas.style.getPropertyValue('--accent'), '#abcdef']));
  }
  flushSync(() => { props.stars = false; });
  expect(canvas.isConnected).toBe(false);
  expect(observers.has(canvas)).toBe(false);
  context.points.length = 0;
  document.documentElement.dataset.theme = 'light';
  await Promise.resolve();
  expect(context.points).toHaveLength(0);
});

it('leaves zoom usable without a 2D context and paints on the next successful resize', async () => {
  const { context, getContext, resize } = await show();
  getContext.mockReturnValueOnce(null);
  resize(640, 480);
  expect(getContext).toHaveBeenCalledWith('2d');
  expect(context.points).toHaveLength(0);
  document.querySelector<HTMLButtonElement>('button[aria-label="Zoom in"]')?.click();
  expect(zoomBy).toHaveBeenCalledWith(1);
  resize(800, 600);
  expect(context.points.length).toBeGreaterThan(0);
});
