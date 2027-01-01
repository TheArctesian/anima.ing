// @vitest-environment jsdom
import { createRawSnippet, flushSync, mount, unmount } from 'svelte';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { installBrowserFakes, settle } from '../view.fixture.svelte';
import LinkConfirm from './LinkConfirm.svelte';
import Notice from './Notice.svelte';

let app: ReturnType<typeof mount>;
let restore: () => void;
beforeEach(() => { restore = installBrowserFakes(); });
afterEach(async () => {
  await unmount(app);
  restore();
  document.body.replaceChildren();
});

function button(label: string) {
  const found = [...document.querySelectorAll('button')].find((item) => item.textContent === label || item.getAttribute('aria-label') === label);
  if (!found) throw new Error(`Missing button: ${label}`);
  return found;
}

const address = 'https://localhost:7443/output?line=4#end';

async function confirmLink(preview: boolean) {
  const onopen = vi.fn();
  const oncancel = vi.fn();
  const choose = vi.fn();
  const alternative = preview ? { label: 'Use port in preview', choose } : undefined;
  app = mount(LinkConfirm, { target: document.body, props: { address, onopen, oncancel, alternative } });
  await settle();
  return { onopen, oncancel, choose };
}

it('K4 §8.7: choosing a local preview leaves the external link unopened', async () => {
  const { onopen, oncancel, choose } = await confirmLink(true);
  expect(document.querySelector('[data-host]')?.textContent).toBe('localhost:7443');
  expect(document.querySelector('[data-address]')?.textContent).toBe(address);
  expect(document.activeElement).toBe(button('Cancel'));
  button('Use port in preview').click();
  expect(choose).toHaveBeenCalledOnce();
  expect(onopen).not.toHaveBeenCalled();
  expect(oncancel).not.toHaveBeenCalled();
});

it('K4 §8.7: only explicit confirmation sends the complete address when preview is unavailable', async () => {
  const { onopen, oncancel } = await confirmLink(false);
  expect(document.body.textContent).not.toContain('Use port in preview');
  expect(onopen).not.toHaveBeenCalled();
  button('Open link').click();
  expect(onopen).toHaveBeenCalledExactlyOnceWith(address);
  expect(oncancel).not.toHaveBeenCalled();
});

it('MOT-007: dismissing a notice does not invoke its optional action', () => {
  const choose = vi.fn();
  const ondismiss = vi.fn();
  const actions = createRawSnippet(() => ({
    render: () => '<button type="button">Retry</button>',
    setup: (node) => {
      node.addEventListener('click', choose);
      return () => node.removeEventListener('click', choose);
    },
  }));
  app = mount(Notice, { target: document.body, props: { text: 'Connection interrupted.', actions, ondismiss } });
  flushSync();
  const status = document.querySelector('[role="status"]');
  expect(status?.textContent).toBe('Connection interrupted.');
  expect(status?.getAttribute('title')).toBe('Connection interrupted.');
  const retry = button('Retry');
  const dismiss = button('Dismiss message');
  expect(retry.nextElementSibling).toBe(dismiss);
  dismiss.click();
  expect(ondismiss).toHaveBeenCalledOnce();
  expect(choose).not.toHaveBeenCalled();
});
