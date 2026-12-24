// @vitest-environment jsdom
import { flushSync, mount, unmount } from 'svelte';
import { expect, it, vi } from 'vitest';
import { cancelChat, listChatModels, sendChat } from '$lib/desktop/model-chat';
import Benchmark from './Benchmark.svelte';

vi.mock('$lib/desktop/model-chat', () => ({
  cancelChat: vi.fn(), sendChat: vi.fn(), listChatModels: vi.fn(),
}));

const origin = 'https://hub.test';

async function setup() {
  vi.clearAllMocks();
  vi.mocked(listChatModels).mockResolvedValue({ data: [
    { id: 'hub' }, { id: '@ollama/a' }, { id: '@lmstudio/b' }, { id: '@local/8080/c' },
  ] });
  const target = document.createElement('div');
  const app = mount(Benchmark, { target, props: { origin } });
  const click = (label: string) => {
    const button = [...target.querySelectorAll('button')].find((b) => b.textContent.trim() === label);
    if (!button) throw new Error(label);
    button.click();
    flushSync();
  };
  flushSync();
  expect(listChatModels).not.toHaveBeenCalled();
  click('Find local models');
  await vi.waitFor(() => expect(target.querySelectorAll('option')).toHaveLength(3));
  expect(sendChat).not.toHaveBeenCalled();
  return { target, app, click };
}

it('compares only local models with the same fixed prompt and measures the first nonempty text', async () => {
  const { target, app, click } = await setup();
  const select = target.querySelector('select');
  if (!select) throw new Error('Missing benchmark selector');
  expect([...select.options].map((o) => o.value)).toEqual(['@ollama/a', '@lmstudio/b', '@local/8080/c']);
  let elapsed = 0;
  const clock = vi.spyOn(performance, 'now').mockImplementation(() => elapsed);
  vi.mocked(sendChat).mockImplementation(async (_, receive) => {
    receive('');
    elapsed += 200;
    receive('abcd');
    elapsed += 800;
    receive('efgh');
  });
  click('Run benchmark');
  await vi.waitFor(() => expect(target.querySelector('tbody')).toBeTruthy());
  expect([...target.querySelectorAll('td')].map((td) => td.textContent)).toEqual(['200 ms', '1000 ms', '2.0']);
  select.value = '@lmstudio/b';
  select.dispatchEvent(new Event('change', { bubbles: true }));
  flushSync();
  click('Run benchmark');
  await vi.waitFor(() => expect(target.querySelectorAll('tbody tr')).toHaveLength(2));
  clock.mockRestore();
  for (const [index, model] of ['@ollama/a', '@lmstudio/b'].entries()) {
    expect(vi.mocked(sendChat).mock.calls[index]?.[0]).toEqual({
      origin, model, requestId: expect.any(String), temperature: 0,
      messages: [{ role: 'user', content: 'Explain how rain forms in exactly 100 English words. Use plain text.' }],
    });
  }
  await unmount(app);
});

it('discards partial responses on cancellation and cancels pending requests on exit', async () => {
  const { target, app, click } = await setup();
  const pending = Promise.withResolvers<undefined>();
  vi.mocked(sendChat).mockImplementation((_, receive) => {
    receive('partial');
    return pending.promise;
  });
  click('Run benchmark');
  click('Cancel benchmark');
  expect(cancelChat).toHaveBeenCalledWith(vi.mocked(sendChat).mock.calls[0]?.[0].requestId);
  pending.resolve(undefined);
  await vi.waitFor(() => expect(target.textContent).toContain('Benchmark cancelled.'));
  expect(target.querySelector('table')).toBeNull();
  vi.mocked(sendChat).mockReturnValueOnce(new Promise(() => undefined));
  click('Run benchmark');
  await unmount(app);
  expect(cancelChat).toHaveBeenLastCalledWith(vi.mocked(sendChat).mock.calls[1]?.[0].requestId);
});
