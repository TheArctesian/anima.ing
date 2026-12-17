// @vitest-environment jsdom
import { flushSync, mount, tick, unmount } from 'svelte';
import { afterEach, expect, it, vi } from 'vitest';
import { Ollama } from '../../../mode/ollama.svelte';
import OllamaControls from './OllamaControls.svelte';

const { change, cancel } = vi.hoisted(() => ({
  change: vi.fn<typeof import('$lib/desktop/model-chat').changeModel>(),
  cancel: vi.fn<typeof import('$lib/desktop/model-chat').cancelChat>(),
}));
vi.mock('$lib/desktop/model-chat', () => ({ changeModel: change, cancelChat: cancel }));
let app: ReturnType<typeof mount> | undefined;

afterEach(async () => {
  if (app) await unmount(app);
  vi.resetAllMocks();
});

function show(model?: string) {
  const refresh = vi.fn();
  const ollama = new Ollama('https://hub.example', refresh);
  app = mount(OllamaControls, { target: document.body, props: { ollama, model } });
  flushSync();
  return { ollama, refresh };
}

async function click(label: string) {
  const button = [...document.querySelectorAll('button')].find((element) => element.textContent.trim() === label);
  if (!button) throw new Error('Missing button ' + label);
  button.click();
  await tick();
}

it('offers a download with no installed models, waits for confirmation and cancels the same request', async () => {
  const { ollama, refresh } = show();
  const input = document.querySelector('input');
  if (!input) throw new Error('Missing model field');
  input.value = 'sample:7b';
  input.dispatchEvent(new Event('input', { bubbles: true }));
  await tick();
  await click('Download…');
  expect(change).not.toHaveBeenCalled();
  expect(document.body.textContent).toContain('sample:7b');
  let finish: (done: boolean) => void = () => undefined;
  change.mockImplementationOnce((_input, progress) => new Promise((resolve) => {
    progress(52);
    finish = resolve;
  }));
  await click('Confirm download');
  const inputSent = change.mock.calls[0]?.[0];
  expect(inputSent).toMatchObject({ action: 'download', model: 'sample:7b', confirmed: true, origin: 'https://hub.example' });
  expect(document.body.textContent).toContain('52%');
  await click('Cancel');
  expect(cancel).toHaveBeenCalledWith(inputSent?.requestId);
  finish(false);
  await tick();
  expect(ollama.status).toContain('Cancelled');
  expect(refresh).toHaveBeenCalledOnce();
});

it('refreshes after loading and reports an unload failure', async () => {
  const { refresh } = show('@ollama/a:7b');
  change.mockResolvedValueOnce(true).mockRejectedValueOnce('Ollama stopped.');
  await click('Load for 5 min');
  expect(change.mock.calls[0]?.[0]).toMatchObject({ action: 'load', model: 'a:7b' });
  expect(document.body.textContent).toContain('Loaded a:7b');
  await click('Unload');
  expect(change.mock.calls[1]?.[0]).toMatchObject({ action: 'unload', model: 'a:7b' });
  expect(document.querySelector('[role="alert"]')?.textContent).toContain('Ollama stopped.');
  expect(refresh).toHaveBeenCalledTimes(2);
});

it('never treats a hub, LM Studio or custom model as an installed Ollama tag', () => {
  show('@local/11435/x');
  expect(document.body.textContent).not.toContain('Unload');
});
