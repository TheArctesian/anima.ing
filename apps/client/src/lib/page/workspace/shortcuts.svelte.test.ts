// @vitest-environment jsdom
import { flushSync, mount, unmount } from 'svelte';
import { expect, it, vi } from 'vitest';
import Preview from '$lib/code/composer/attachments/Preview.svelte';
import { ATTACHMENTS } from '$lib/code/composer/attachments/fixture';
import { installAnimations } from '$lib/forms/animations.fixture';

const workspace = $state({ active: true });
vi.mock('$lib/page/workspace/context', () => ({ usePage: () => workspace }));

it('leaves arrow keys to the visible page when a retained preview is hidden', async () => {
  installAnimations();
  const onOpen = vi.fn();
  const app = mount(Preview, {
    target: document.body,
    props: { images: ATTACHMENTS.slice(0, 2), openId: 'a-image', onOpen, onClose: vi.fn() },
  });
  try {
    const right = () => window.dispatchEvent(new KeyboardEvent('keydown', { key: 'ArrowRight', cancelable: true }));
    flushSync();
    expect(right()).toBe(false);
    expect(onOpen).toHaveBeenCalledTimes(1);
    flushSync(() => { workspace.active = false; });
    expect(right()).toBe(true);
    expect(onOpen).toHaveBeenCalledTimes(1);
    flushSync(() => { workspace.active = true; });
    expect(right()).toBe(false);
    expect(onOpen).toHaveBeenCalledTimes(2);
  } finally {
    await unmount(app);
  }
});
