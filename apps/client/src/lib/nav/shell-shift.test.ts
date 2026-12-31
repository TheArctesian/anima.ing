// @vitest-environment jsdom
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { runs } from '../motion/engine.fixture';
import { spring } from '../motion/tokens';
import { shiftShell } from './shell-shift';

vi.mock('motion', async (importOriginal) => ({
  ...(await importOriginal<typeof import('motion')>()),
  animate: (await import('../motion/engine.fixture')).fakeRun,
}));

const ROOM = 80;

function page() {
  document.body.innerHTML = `
    <nav data-shell-shift><a id="item">Devices</a></nav>
    <main data-shell-shift>
      <div id="stage"><div id="flow"></div><div id="still"></div><div id="shell"><div id="panel" style="position: fixed"></div><div id="beside"></div></div></div>
      <div id="tabs"></div>
    </main>`;
  const place = (id: string, moves = true) => {
    const node = document.getElementById(id) as HTMLElement;
    node.getBoundingClientRect = () => {
      const [x = 0, y = 0] = node.style.translate.split(/\s+/).filter((part) => part !== '').map((part) => Number.parseFloat(part));
      const base = moves && document.documentElement.hasAttribute('data-shifted') ? ROOM : 0;
      return new DOMRect(x, base + y, 100, 40);
    };
    return node;
  };
  for (const id of ['flow', 'shell', 'panel', 'beside', 'tabs']) place(id);
  place('still', false);
  // The stage holds a fixed element, so it is not moved itself: its in-flow children are.
  return { item: place('item'), stage: place('stage'), el: (id: string) => document.getElementById(id) as HTMLElement };
}

beforeEach(() => {
  runs.length = 0;
});

afterEach(() => {
  document.documentElement.removeAttribute('data-shifted');
  document.body.innerHTML = '';
});

function shift(reduced: boolean) {
  const root = document.documentElement;
  shiftShell(root, () => root.toggleAttribute('data-shifted'), { reduced });
}

const lifted = (node: HTMLElement) => node.style.translate;
const later = () => new Promise((done) => setTimeout(done));

it('MOT-002: when the layout changes the bar items and the page move from where they were on spring-default', () => {
  const { item, el } = page();
  const stage = el('flow');
  shift(false);
  expect(document.documentElement.hasAttribute('data-shifted')).toBe(true);
  expect([lifted(item), lifted(stage)]).toEqual(['0px -80px', '0px -80px']);
  expect(runs.filter((run) => run.keyframes.at(-1) === 0)).not.toHaveLength(0);
  expect(runs.at(-1)?.options).toMatchObject({ stiffness: spring.default.stiffness, damping: spring.default.damping });
});

it('MOT-002: a change mid-flight starts from the place on screen, not from the layout', () => {
  const { item, el } = page();
  const stage = el('flow');
  shift(false);
  for (const run of runs) run.frame(run.keyframes[0] === 0 ? 0 : -ROOM / 2);
  shift(false);
  expect([lifted(item), lifted(stage)]).toEqual(['0px 40px', '0px 40px']);
});

it('MOT-040: under reduced motion the page is in place at once and nothing is left translated', async () => {
  const { el } = page();
  const stage = el('flow');
  shift(true);
  await later();
  expect(runs).toEqual([]);
  expect(stage.getBoundingClientRect().top).toBe(ROOM);
  expect(stage.style.translate).toBe('');
});

it('a flight that has arrived leaves no translate on the page, so a fixed modal inside it is placed by the window', async () => {
  const { el } = page();
  const stage = el('flow');
  shift(false);
  for (const run of runs) run.finish();
  await later();
  expect(stage.style.translate).toBe('');
});

it('NET-004: an element with a fixed element inside is not translated, its in-flow children are; the fixed element stays', () => {
  const { stage, el } = page();
  shift(false);
  expect([stage, el('shell'), el('panel')].map((node) => node.style.translate)).toEqual(['', '', '']);
  expect([el('flow'), el('beside'), el('tabs')].map((node) => node.style.translate)).toEqual(['0px -80px', '0px -80px', '0px -80px']);
});

it('MOT-002: an element that does not change place gets no translate', () => {
  const { el } = page();
  shift(false);
  expect(el('still').style.translate).toBe('');
});

it('NAV-006: when the bar collapses the page glides left to its new edge on spring-default; the bar items stay put', () => {
  document.body.innerHTML = `<nav data-shell-shift><a id="item">Devices</a></nav><main data-shell-shift><div id="tabs"></div></main>`;
  const tabs = document.getElementById('tabs') as HTMLElement;
  const item = document.getElementById('item') as HTMLElement;
  const edge = () => (document.documentElement.dataset['nav'] === 'icons' ? 84 : 208);
  tabs.getBoundingClientRect = () => new DOMRect(edge() + (Number.parseFloat(tabs.style.translate) || 0), 0, 100, 40);
  item.getBoundingClientRect = () => new DOMRect(0, 0, 100, 40);
  shiftShell(document.documentElement, () => {
    document.documentElement.dataset['nav'] = 'icons';
  }, { reduced: false });
  expect(lifted(tabs)).toBe('124px 0px');
  expect(item.style.translate).toBe('');
  expect(runs.at(-1)?.options).toMatchObject({ stiffness: spring.default.stiffness, damping: spring.default.damping });
  delete document.documentElement.dataset['nav'];
});
