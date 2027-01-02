// @vitest-environment jsdom
import { flushSync, mount, unmount } from 'svelte';
import { afterEach, expect, it, vi } from 'vitest';
import PlaceChoice from './PlaceChoice.svelte';

const atlas = vi.hoisted(() => ({
  open: vi.fn(),
  observe: vi.fn<(changed: (zoom: number) => void, failure: (online: boolean) => void) => void>(),
  face: vi.fn(),
  remove: vi.fn(),
  dispose: vi.fn(),
}));

// Keep the actual city lookup, pin attachments and location radios. Only the GPU renderer is replaced.
vi.mock('$lib/devices/atlas/map/globe', () => ({
  Globe: class {
    constructor(surface: HTMLElement, passive: boolean) { atlas.open(surface, passive); }
    observe = atlas.observe;
    face = atlas.face;
    marker = vi.fn(() => atlas.remove);
    dispose = atlas.dispose;
  },
}));

const places = [
  { id: 'fsn1', name: 'Falkenstein' },
  { id: 'ash', name: 'Ashburn, VA' },
  { id: 'local', name: 'Unknown region' },
];
let app: ReturnType<typeof mount> | undefined;

async function close(): Promise<void> {
  if (app !== undefined) await unmount(app);
  app = undefined;
}

afterEach(async () => {
  await close();
  vi.unstubAllGlobals();
  vi.clearAllMocks();
  document.body.replaceChildren();
});

function open(webgl: boolean) {
  vi.stubGlobal('WebGL2RenderingContext', webgl ? vi.fn() : undefined);
  const onchoose = vi.fn((id: string) => { props.chosen = id; });
  const props = $state({ label: 'Location', places, chosen: 'local', onchoose });
  app = mount(PlaceChoice, { target: document.body, props });
  flushSync();
  return onchoose;
}

function radio(id: string): HTMLInputElement {
  const input = document.querySelector<HTMLInputElement>(`[role="radiogroup"][aria-label="Location"] input[type="radio"][value="${id}"]`);
  if (input === null) throw new Error(`Missing location ${id}`);
  return input;
}

it('faces the first known city for an unmapped choice and keeps pointer pins and radios in sync', async () => {
  const choose = open(true);
  await vi.waitFor(() => { expect(atlas.face).toHaveBeenCalledWith({ latitude: 50, longitude: 12 }); });
  expect(atlas.open).toHaveBeenCalledWith(document.querySelector('.surface'), true);
  expect(radio('local').checked).toBe(true);
  const pins = [...document.querySelectorAll<HTMLButtonElement>('[aria-hidden="true"] button[title]')];
  expect(pins.map((pin) => pin.title)).toEqual(['Falkenstein', 'Ashburn, VA']);
  expect(pins.every((pin) => pin.tabIndex === -1)).toBe(true);
  flushSync(() => { pins[1]?.click(); });
  expect(choose).toHaveBeenCalledExactlyOnceWith('ash');
  expect(radio('ash').checked).toBe(true);
  expect(pins[1]?.classList.contains('chosen')).toBe(true);
  expect(atlas.face).toHaveBeenLastCalledWith({ latitude: 39, longitude: -77 });
  flushSync(() => { radio('fsn1').click(); });
  expect(pins[0]?.classList.contains('chosen')).toBe(true);
  expect(atlas.face).toHaveBeenLastCalledWith({ latitude: 50, longitude: 12 });
  await close();
  expect(atlas.remove).toHaveBeenCalledTimes(2);
  expect(atlas.dispose).toHaveBeenCalledOnce();
});

it('removes the pins after context loss and still accepts a location through its radio', async () => {
  const choose = open(true);
  await vi.waitFor(() => { expect(atlas.observe).toHaveBeenCalledOnce(); });
  expect(document.querySelector('.surface')).not.toBeNull();
  flushSync(() => { atlas.observe.mock.calls[0]?.[1](false); });
  expect(document.querySelector('.globe')).toBeNull();
  expect(atlas.remove).toHaveBeenCalledTimes(2);
  flushSync(() => { radio('ash').click(); });
  expect(choose).toHaveBeenCalledExactlyOnceWith('ash');
  expect(radio('ash').checked).toBe(true);
  await close();
  expect(atlas.dispose).toHaveBeenCalledOnce();
});

it('offers the same locations without WebGL and never constructs the renderer', () => {
  const choose = open(false);
  expect(document.querySelector('.globe')).toBeNull();
  expect(radio('local').checked).toBe(true);
  flushSync(() => { radio('fsn1').click(); });
  expect(choose).toHaveBeenCalledExactlyOnceWith('fsn1');
  expect(radio('fsn1').checked).toBe(true);
  expect(atlas.open).not.toHaveBeenCalled();
});
