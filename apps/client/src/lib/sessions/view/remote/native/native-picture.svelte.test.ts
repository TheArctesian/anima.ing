// @vitest-environment jsdom
import { flushSync, mount, unmount } from 'svelte';
import { afterEach, expect, it, vi } from 'vitest';
import type { NativeScreen } from '../../../tunnel/native/screen';
import NativePicture from './NativePicture.svelte';

let app: ReturnType<typeof mount> | undefined;
const previousHit = Object.getOwnPropertyDescriptor(document, 'elementFromPoint');

afterEach(async () => {
  if (app) await unmount(app);
  app = undefined;
  vi.restoreAllMocks();
  vi.unstubAllGlobals();
  vi.useRealTimers();
  if (previousHit) Object.defineProperty(document, 'elementFromPoint', previousHit);
  else Reflect.deleteProperty(document, 'elementFromPoint');
  document.body.replaceChildren();
});

function picture() {
  vi.useFakeTimers({ toFake: ['requestAnimationFrame', 'cancelAnimationFrame', 'performance'] });
  const observe = vi.fn();
  const disconnect = vi.fn();
  vi.stubGlobal('ResizeObserver', class {
    observe = observe;
    disconnect = disconnect;
  });
  const frame = new DOMRect(20, 40, 216, 120);
  const menu = document.createElement('nav');
  const item = document.createElement('button');
  menu.append(item);
  const box = new DOMRect(20, 40, 120, 72);
  vi.spyOn(Element.prototype, 'getBoundingClientRect').mockImplementation(function rect(this: Element) {
    if (this.hasAttribute('data-native-picture')) return frame;
    if (this === menu) return box;
    return new DOMRect();
  });
  document.elementFromPoint = (x, y) => menu.isConnected && x < box.right && y < box.bottom ? item : null;
  const place = vi.fn<NativeScreen['place']>();
  app = mount(NativePicture, { target: document.body, props: { screen: { place } } });
  flushSync();
  expect(observe).toHaveBeenCalledWith(document.querySelector('[data-native-picture]'));
  expect(place).toHaveBeenCalledExactlyOnceWith({ x: 20, y: 40, width: 216, height: 120 }, []);
  return { place, menu, frame, disconnect };
}

it('RA-084: the native picture leaves a whole menu free and reclaims the area on close', async () => {
  const { place, menu } = picture();
  document.body.append(menu);
  await Promise.resolve();
  vi.advanceTimersToNextFrame();
  const frame = { x: 20, y: 40, width: 216, height: 120 };
  expect(place).toHaveBeenLastCalledWith(frame, [{ x: 20, y: 40, width: 120, height: 72 }]);
  vi.advanceTimersByTime(640);
  expect(place).toHaveBeenCalledTimes(2);
  menu.remove();
  await Promise.resolve();
  vi.advanceTimersToNextFrame();
  expect(place).toHaveBeenNthCalledWith(3, frame, []);
});

it('RA-084: collapse hides the native picture and disposal cancels a queued resize', async () => {
  const { place, frame, disconnect } = picture();
  frame.width = 0;
  window.dispatchEvent(new Event('resize'));
  vi.advanceTimersToNextFrame();
  expect(place).toHaveBeenNthCalledWith(2, undefined, []);
  frame.width = 320;
  window.dispatchEvent(new Event('resize'));
  vi.advanceTimersToNextFrame();
  expect(place).toHaveBeenNthCalledWith(3, { x: 20, y: 40, width: 320, height: 120 }, []);
  frame.width = 480;
  window.dispatchEvent(new Event('resize'));
  if (!app) throw new Error('Native picture missing');
  await unmount(app);
  app = undefined;
  expect(disconnect).toHaveBeenCalledOnce();
  expect(place).toHaveBeenNthCalledWith(4, undefined, []);
  window.dispatchEvent(new Event('resize'));
  vi.advanceTimersByTime(640);
  expect(place).toHaveBeenCalledTimes(4);
});
