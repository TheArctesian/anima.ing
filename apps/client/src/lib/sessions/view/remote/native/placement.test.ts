// @vitest-environment jsdom
import { afterEach, expect, it } from 'vitest';
import { coveredAreas, paneArea } from './placement';

afterEach(() => {
  document.body.replaceChildren();
});

function box(element: Element, ...at: [x: number, y: number, width: number, height: number]): Element {
  element.getBoundingClientRect = () => new DOMRect(...at);
  return element;
}

function page() {
  document.body.innerHTML = '<main><div id="pane"></div><nav><div id="menu"><button></button></div></nav></main>';
  const at = (id: string) => document.querySelector(id) as Element;
  const pane = box(at('#pane'), 0, 50, 400, 600);
  box(at('nav'), 0, 0, 400, 50);
  const menu = box(at('#menu'), 200, 50, 150, 200);
  const button = box(at('button'), 210, 60, 130, 40);
  return { pane, menu, button };
}

it('leaves the whole menu free, not only the button under the point', () => {
  const { pane, menu, button } = page();
  const inside = (area: DOMRect, x: number, y: number) => x >= area.left && x <= area.right && y >= area.top && y <= area.bottom;
  const elementFromPoint = (x: number, y: number) =>
    [button, menu, pane].find((element) => inside(element.getBoundingClientRect(), x, y)) ?? null;
  expect(coveredAreas(pane, { elementFromPoint })).toEqual([{ x: 200, y: 50, width: 150, height: 200 }]);
});

it('a pane with nothing over it has no hole, and a pane that is not shown has no place', () => {
  const { pane } = page();
  expect(coveredAreas(pane, { elementFromPoint: () => pane })).toEqual([]);
  expect(paneArea(pane)).toEqual({ x: 0, y: 50, width: 400, height: 600 });
  expect(paneArea(box(pane, 0, 0, 0, 0))).toBeUndefined();
});
