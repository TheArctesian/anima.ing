// @vitest-environment jsdom
import { expect, it, vi } from 'vitest';
import { historyKeys } from './keys';

function setup() {
  const lane = document.createElement('section');
  const input = document.createElement('textarea');
  lane.append(input);
  const pause = vi.fn();
  const jump = vi.fn();
  const update = vi.fn();
  lane.scrollTo = vi.fn();
  const keydown = historyKeys(vi.fn(), pause, jump, update);
  lane.addEventListener('keydown', keydown);
  return { lane, input, pause, jump, update };
}

function boundary(key: string, options: KeyboardEventInit = {}) {
  return new KeyboardEvent('keydown', { key, bubbles: true, cancelable: true, ...options });
}

it('stops following before Home and immediately records each boundary', () => {
  const { lane, pause, jump, update } = setup();
  expect(lane.dispatchEvent(boundary('Home'))).toBe(false);
  expect(pause).toHaveBeenCalledBefore(vi.mocked(lane.scrollTo));
  expect(lane.scrollTo).toHaveBeenCalledWith({ top: 0, behavior: 'instant' });
  expect(update).toHaveBeenCalledWith(lane);
  expect(lane.dispatchEvent(boundary('End'))).toBe(false);
  expect(jump).toHaveBeenCalledWith(lane, false);
  expect(update).toHaveBeenCalledTimes(2);
});

it('leaves editing, composition, modified shortcuts and canceled events alone', () => {
  const { lane, input, pause, jump, update } = setup();
  for (const key of ['Home', 'End']) {
    expect(input.dispatchEvent(boundary(key))).toBe(true);
    for (const option of ['isComposing', 'ctrlKey', 'metaKey', 'altKey', 'shiftKey']) {
      expect(lane.dispatchEvent(boundary(key, { [option]: true }))).toBe(true);
    }
    const handled = boundary(key);
    handled.preventDefault();
    lane.dispatchEvent(handled);
  }
  expect(pause).not.toHaveBeenCalled();
  expect(lane.scrollTo).not.toHaveBeenCalled();
  expect(jump).not.toHaveBeenCalled();
  expect(update).not.toHaveBeenCalled();
});
