// @vitest-environment jsdom
import { flushSync, mount, unmount } from 'svelte';
import { expect, it, vi } from 'vitest';
import ThreadFind from './ThreadFind.svelte';

it('keeps the chosen Find occurrence when earlier history regroups and remounts its reply', async () => {
  vi.useFakeTimers();
  const transcript = document.createElement('main');
  const reply = '<div data-reply-key="seq-50"><p>nee<em>dle</em> and <strong>needle</strong></p></div>';
  transcript.innerHTML = `
    <article data-turn-key="seq-21"><p>needle</p></article>
    <article data-turn-key="seq-50">${reply}</article>
    <article data-turn-key="seq-52"><p>needle</p></article>
  `;
  document.body.append(transcript);
  const app = mount(ThreadFind, { target: document.body, props: { root: transcript, onClose: () => undefined } });
  try {
    flushSync();
    const input = document.querySelector<HTMLInputElement>('input[aria-label="Find in thread"]') ?? expect.fail('Find input missing');
    const next = document.querySelector<HTMLButtonElement>('button[aria-label="Next match"]') ?? expect.fail('Next match missing');
    const count = document.querySelector('[aria-live="polite"]') ?? expect.fail('Find count missing');
    input.value = 'needle';
    input.dispatchEvent(new Event('input', { bubbles: true }));
    flushSync();
    next.click();
    next.click();
    flushSync();
    expect(count.textContent).toBe('3/4');

    transcript.innerHTML = `
      <article data-turn-key="seq-12"><p>needle</p></article>
      <article data-turn-key="seq-21"><p>needle</p></article>
      <article data-turn-key="seq-49"><p>Earlier prompt</p>${reply}</article>
      <article data-turn-key="seq-52"><p>needle</p></article>
    `;
    await vi.advanceTimersByTimeAsync(120);
    flushSync();
    expect(count.textContent).toBe('4/5');
    expect(document.activeElement).toBe(input);
  } finally {
    await unmount(app);
    transcript.remove();
    vi.useRealTimers();
  }
});
