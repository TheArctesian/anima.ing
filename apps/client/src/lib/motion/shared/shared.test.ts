// @vitest-environment jsdom
import { beforeEach, expect, it, vi } from 'vitest';
import { runs } from '../engine.fixture';
import { spring } from '../tokens';
import { sharedItem } from './shared';

vi.mock('motion', async (importOriginal) => ({
  ...(await importOriginal<typeof import('motion')>()),
  animate: (await import('../engine.fixture')).fakeRun,
}));

const moving = { preference: { reduced: false } };
const key = 'device-7-name';

function pair(text: string, rest: number): [number, number] {
  const [x = rest, y = x] = text
    .split(' ')
    .filter((part) => part !== '')
    .map((part) => Number.parseFloat(part));
  return [x, y];
}

interface Layout {
  top: number;
  left: number;
  width: number;
  height: number;
}

function box(layout: Layout): HTMLElement {
  const node = document.createElement('span');
  document.body.append(node);
  node.getBoundingClientRect = () => {
    const [x, y] = pair(node.style.translate, 0);
    const [sx, sy] = pair(node.style.scale, 1);
    const width = layout.width * sx;
    const height = layout.height * sy;
    return new DOMRect(
      layout.left + x + (layout.width - width) / 2,
      layout.top + y + (layout.height - height) / 2,
      width,
      height,
    );
  };
  return node;
}

function card(): HTMLElement {
  const node = box({ top: 300, left: 40, width: 100, height: 20 });
  node.dataset.shared = key;
  return node;
}

function header(): HTMLElement {
  return box({ top: 20, left: 20, width: 200, height: 40 });
}

function attach(node: HTMLElement, options = moving): () => void {
  const detach = sharedItem(key, options)(node);
  if (typeof detach !== 'function') throw new Error('sharedItem must return a cleanup');
  return detach;
}

/** The items that mounted together depart in the next microtask, before the next paint. */
const departed = () => Promise.resolve();

/** Lets the playback's promise chain run; no timer is involved (MOT-042). */
async function settled(): Promise<void> {
  for (let turn = 0; turn < 10; turn += 1) await Promise.resolve();
}

beforeEach(() => {
  document.body.replaceChildren();
  runs.length = 0;
});

it('card to detail: the element is marked with its shared key', () => {
  const node = header();
  attach(node);
  expect(node.dataset.shared).toBe(key);
});

it('card to detail: with no element on the outgoing page, nothing animates', async () => {
  const node = header();
  attach(node);
  await departed();
  expect(runs).toEqual([]);
  expect(node.style.translate).toBe('');
  expect(node.style.scale).toBe('');
});

it('card to detail: an element with another key is not a counterpart', async () => {
  const other = card();
  other.dataset.shared = 'device-8-name';
  attach(header());
  await departed();
  expect(runs).toEqual([]);
});

const copy = () => document.querySelector<HTMLElement>('[data-flight]');

it('card to detail, MOT-006: a copy starts on the card rect and springs to the item by translate and scale', async () => {
  card();
  const node = header();

  attach(node);
  await departed();

  expect(runs.map((run) => run.keyframes)).toEqual([
    [-30, 0],
    [270, 0],
    [0.5, 1],
    [0.5, 1],
  ]);
  for (const run of runs) {
    expect(run.options).toMatchObject({ type: 'spring', stiffness: spring.move.stiffness, damping: spring.move.damping });
  }
  expect(copy()?.style.translate).not.toBe('');
  expect(copy()?.style.scale).not.toBe('');
});

it('card to detail: the copy flies above both pages at full strength while the item waits, hidden', async () => {
  card();
  const node = header();

  attach(node);
  await departed();

  expect(copy()?.style.position).toBe('fixed');
  expect(copy()?.style.opacity).toBe('1');
  expect(copy()?.getAttribute('aria-hidden')).toBe('true');
  expect(copy()?.dataset.shared).toBe(key);
  expect(node.style.opacity).toBe('0');
});

it('card to detail: when the copy lands it is removed and the item shows', async () => {
  card();
  const node = header();
  attach(node);
  await departed();

  for (const run of runs) run.finish();
  await settled();

  expect(copy()).toBeNull();
  expect(node.style.opacity).toBe('');
});

it('card to detail: the card is hidden during the flight and shown again when it lands', async () => {
  const old = card();
  old.style.opacity = '0.8';
  attach(header());
  await departed();

  expect(old.style.opacity).toBe('0');
  for (const run of runs) run.finish();
  await settled();

  expect(old.style.opacity).toBe('0.8');
});

it('card to detail: with several outgoing pages, the last one mounted is the counterpart', async () => {
  const first = card();
  const second = box({ top: 100, left: 70, width: 100, height: 20 });
  second.dataset.shared = key;
  const node = header();

  attach(node);
  await departed();

  expect(runs[1]?.keyframes).toEqual([70, 0]);
  expect(second.style.opacity).toBe('0');
  expect(first.style.opacity).toBe('');
});

it('card to detail: an element that left the document is not a counterpart', async () => {
  const old = card();
  old.remove();
  attach(header());
  await departed();
  expect(runs).toEqual([]);
});

it('card to detail: an element of a retained page that is hidden is not a counterpart', async () => {
  const page = document.createElement('div');
  page.hidden = true;
  document.body.append(page);
  page.append(card());
  attach(header());
  await departed();
  expect(runs).toEqual([]);
});

it('MOT-040: under reduced motion nothing moves and the card is not hidden', async () => {
  const old = card();
  const node = header();

  attach(node, { preference: { reduced: true } });
  await departed();

  expect(runs).toEqual([]);
  expect(node.getBoundingClientRect()).toEqual(new DOMRect(20, 20, 200, 40));
  expect(old.style.opacity).toBe('');
});

it('card to detail: detaching mid-flight stops the flight and clears the styles it wrote', async () => {
  const old = card();
  const node = header();
  const detach = attach(node);
  await departed();
  runs[1]?.frame(100);

  detach();

  expect(runs.every((run) => run.stops === 1)).toBe(true);
  expect(node.style.translate).toBe('');
  expect(node.style.scale).toBe('');
  expect(node.dataset.shared).toBeUndefined();
  expect(old.style.opacity).toBe('');
  expect(copy()).toBeNull();
});

it('card to detail: detaching after no flight leaves the styles it did not write', async () => {
  const node = header();
  node.style.translate = '4px 0px';
  node.style.scale = '0.9';

  const detach = attach(node);
  await departed();
  detach();

  expect(node.style.translate).toBe('4px 0px');
  expect(node.style.scale).toBe('0.9');
  expect(node.dataset.shared).toBeUndefined();
});

it('MOT-002: a page that mounts mid-flight starts from where the flying copy is on screen', async () => {
  card();
  attach(header());
  await departed();
  const first = copy();
  if (first === null) throw new Error('no copy in flight');
  first.getBoundingClientRect = () => {
    const [x, y] = pair(first.style.translate, 0);
    const [sx] = pair(first.style.scale, 1);
    return new DOMRect(20 + x + (200 - 200 * sx) / 2, 20 + y + (40 - 40 * sx) / 2, 200 * sx, 40 * sx);
  };
  runs[0]?.frame(-10);
  runs[1]?.frame(100);
  runs[2]?.frame(0.75);
  runs[3]?.frame(0.75);
  runs.length = 0;

  attach(box({ top: 400, left: 20, width: 200, height: 40 }));
  await departed();

  expect(runs.map((run) => run.keyframes)).toEqual([
    [-10, 0],
    [-280, 0],
    [0.75, 1],
    [0.75, 1],
  ]);
  expect(document.querySelectorAll('[data-flight]')).toHaveLength(1);
  expect(first.isConnected).toBe(false);
});

it('card to detail: items that mount together each fly from the counterpart of their own key', async () => {
  const names = ['device-1-name', 'device-2-name', 'device-3-name'];
  const old = names.map((name, index) => {
    const node = box({ top: 100 * index, left: 0, width: 100, height: 20 });
    node.dataset.shared = name;
    return node;
  });
  const arriving = names.map((name) => {
    const node = box({ top: 0, left: 0, width: 100, height: 20 });
    sharedItem(name, moving)(node);
    return node;
  });

  await departed();

  expect(runs.filter((_, index) => index % 4 === 1).map((run) => run.keyframes)).toEqual([
    [0, 0],
    [100, 0],
    [200, 0],
  ]);
  expect(document.querySelectorAll('[data-flight]')).toHaveLength(3);
  expect([...old, ...arriving].every((node) => node.style.opacity === '0')).toBe(true);
});

it('card to detail: an item that leaves before it departs does not fly, and the card stays on screen', async () => {
  const old = card();
  const node = header();

  attach(node)();
  await departed();

  expect(runs).toEqual([]);
  expect(copy()).toBeNull();
  expect(old.style.opacity).toBe('');
  expect(node.style.opacity).toBe('');
});
