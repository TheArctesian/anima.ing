import { afterEach, expect, it, vi } from 'vitest';
import { crossFadeView } from './cross-fade';

const unhandled: unknown[] = [];
const record = (reason: unknown) => unhandled.push(reason);

afterEach(() => {
  process.off('unhandledRejection', record);
  unhandled.length = 0;
});

it('MV-006: a transition the browser skips raises no unhandled rejection, and the change still applies', async () => {
  process.on('unhandledRejection', record);
  const skipped = () => Promise.reject(new DOMException('Transition was skipped', 'AbortError'));
  const change = vi.fn();
  crossFadeView(change, {
    startViewTransition: (update) => {
      update();
      return { ready: skipped(), finished: skipped(), updateCallbackDone: skipped() };
    },
  });
  await new Promise((resolve) => setTimeout(resolve, 0));
  expect(change).toHaveBeenCalledOnce();
  expect(unhandled).toEqual([]);
});
