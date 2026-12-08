// @vitest-environment jsdom
import { flushSync, mount, unmount } from 'svelte';
import { expect, it, vi } from 'vitest';
import ChangesPanel from './ChangesPanel.svelte';

const patch = '@@ -3,0 +3,1 @@\n+first change\n@@ -29,0 +30,1 @@\n+next change';

it('jumps within the selected file and keeps navigation focused at the last hunk', async () => {
  const original = Element.prototype.scrollIntoView;
  const reveal = vi.fn(function (this: Element) { return this.textContent; });
  Element.prototype.scrollIntoView = reveal;
  const view = mount(ChangesPanel, {
    target: document.body,
    props: {
      scope: { scope: 'turn', turn: 1 }, turns: [1],
      changes: {
        additions: 3, deletions: 0, truncated: false,
        files: [
          { path: 'before.txt', kind: 'modified', additions: 1, deletions: 0, patch: '@@ -1,0 +1,1 @@\n+only change' },
          { path: 'review.txt', kind: 'modified', additions: 2, deletions: 0, patch },
        ],
      },
      onScope: vi.fn(), onRefresh: vi.fn(),
    },
  });
  try {
    flushSync();
    expect(document.querySelector('[aria-label="Hunk navigation for before.txt"]')).toBeNull();
    const group = document.querySelector('[aria-label="Hunk navigation for review.txt"]') ?? expect.fail('Missing hunk navigation');
    const [previous, next] = group.querySelectorAll<HTMLButtonElement>('button');
    const status = group.querySelector('[role="status"]');
    expect(status?.textContent).toBe('Hunk 1 of 2');
    expect(previous?.getAttribute('aria-disabled')).toBe('true');
    previous?.click();
    expect(reveal).not.toHaveBeenCalled();

    next?.focus();
    next?.click();
    flushSync();
    expect(status?.textContent).toBe('Hunk 2 of 2');
    expect(reveal.mock.results.at(-1)?.value).toContain('@@ -29,0 +30,1 @@');
    expect(document.activeElement).toBe(next);
    expect(next?.getAttribute('aria-disabled')).toBe('true');
    next?.click();
    expect(reveal).toHaveBeenCalledTimes(1);

    previous?.click();
    flushSync();
    expect(status?.textContent).toBe('Hunk 1 of 2');
    expect(reveal.mock.results.at(-1)?.value).toContain('@@ -3,0 +3,1 @@');
  } finally {
    await unmount(view);
    Element.prototype.scrollIntoView = original;
  }
});
