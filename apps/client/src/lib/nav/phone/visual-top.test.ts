// @vitest-environment jsdom
import { expect, it, vi } from 'vitest';
import { followVisualTop, keyboardOpen, type Page } from './visual-top';

it('MOB-011: the root follows where the visible area is and how tall it is, and stops when asked', () => {
  const area = Object.assign(new EventTarget(), { offsetTop: 0, height: 874, width: 402 });
  const root = document.createElement('div');
  const stop = followVisualTop(root, area);
  expect(root.style.getPropertyValue('--visual-block-start')).toBe('0px');

  area.offsetTop = 72;
  area.height = 520;
  area.dispatchEvent(new Event('resize'));
  expect(root.style.getPropertyValue('--visual-block-start')).toBe('72px');
  expect(root.style.getPropertyValue('--visual-block-size')).toBe('520px');

  stop();
  area.offsetTop = 10;
  area.dispatchEvent(new Event('scroll'));
  expect(root.style.getPropertyValue('--visual-block-start')).toBe('72px');
});

it('M2-9: while the keyboard is open the root says so, and when it closes the page goes back to its scroll', () => {
  const area = Object.assign(new EventTarget(), { offsetTop: 0, height: 874, width: 402 });
  const page = Object.assign(new EventTarget(), { scrollY: 120, scrollTo: vi.fn() });
  const root = document.createElement('div');
  followVisualTop(root, area, page as unknown as Page);
  expect(root.dataset['keyboard']).toBeUndefined();

  page.dispatchEvent(new Event('focusin'));
  area.height = 520;
  page.scrollY = 400;
  area.dispatchEvent(new Event('resize'));
  expect(root.dataset['keyboard']).toBe('');

  area.height = 874;
  area.dispatchEvent(new Event('resize'));
  expect(root.dataset['keyboard']).toBeUndefined();
  expect(page.scrollTo).toHaveBeenCalledWith(0, 120);
});

it('M2-9: a turn of the phone is not a keyboard', () => {
  const area = Object.assign(new EventTarget(), { offsetTop: 0, height: 874, width: 402 });
  const root = document.createElement('div');
  followVisualTop(root, area, Object.assign(new EventTarget(), { scrollY: 0, scrollTo: vi.fn() }) as unknown as Page);
  Object.assign(area, { width: 874, height: 402 });
  area.dispatchEvent(new Event('resize'));
  expect(root.dataset['keyboard']).toBeUndefined();
});

it('M2-9: the bar of words of iOS alone is not a keyboard', () => {
  expect(keyboardOpen(800, 874)).toBe(false);
  expect(keyboardOpen(520, 874)).toBe(true);
});
