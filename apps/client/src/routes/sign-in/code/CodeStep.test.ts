// @vitest-environment jsdom
import { flushSync, mount, unmount } from 'svelte';
import { expect, it, vi } from 'vitest';
import CodeStep from './CodeStep.svelte';

it.each([true, false])('M6-7 allows skipping the code only when optional (required %s)', async (required) => {
  const target = document.createElement('div');
  const onskip = vi.fn();
  const app = mount(CodeStep, { target, props: { required, busy: false, onskip, oncomplete: vi.fn(), onback: vi.fn() } });
  flushSync();
  const skip = [...target.querySelectorAll('button')].find((button) => /without a code|No code/.test(button.textContent));
  expect(Boolean(skip)).toBe(!required);
  skip?.click();
  expect(onskip).toHaveBeenCalledTimes(required ? 0 : 1);
  await unmount(app);
});
