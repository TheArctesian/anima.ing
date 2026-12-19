// @vitest-environment jsdom
import { flushSync, mount, tick, unmount } from 'svelte';
import { afterEach, expect, it, vi } from 'vitest';
import { RuntimeChanges } from '../../../mode/runtime.svelte';
import RuntimeControls from './RuntimeControls.svelte';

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

function show(model?: string, loaded?: boolean, bytes?: number) {
  const refresh = vi.fn();
  const changes = new RuntimeChanges('https://hub.example', refresh);
  app = mount(RuntimeControls, { target: document.body, props: { changes, model, loaded, bytes } });
  flushSync();
  return { changes, refresh };
}

async function click(label: string) {
  const button = [...document.querySelectorAll('button')].find((element) => element.textContent.trim() === label);
  if (!button) throw new Error('Missing button ' + label);
  button.click();
  await tick();
}

it('offers a download with no installed models, waits for confirmation and cancels the same request', async () => {
  const { changes, refresh } = show();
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
  expect(changes.status).toContain('Cancelled');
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

it('never treats a custom model as an installed Ollama tag', () => {
  show('@local/11435/x');
  expect(document.body.textContent).not.toContain('Unload');
  expect(document.body.textContent).not.toContain('Delete…');
});

it('reviews LM Studio catalog downloads without an inventory and tracks whole-job progress', async () => {
  const { refresh } = show();
  const select = document.querySelector('select');
  const input = document.querySelector('input');
  if (!select || !input) throw new Error('Missing runtime controls');
  select.value = 'lmstudio';
  select.dispatchEvent(new Event('change', { bubbles: true }));
  input.value = 'ibm/granite-4-micro';
  input.dispatchEvent(new Event('input', { bubbles: true }));
  await tick();
  await click('Download…');
  expect(change).not.toHaveBeenCalled();
  expect(document.body.textContent).toContain('LM Studio catalog');
  let finish: (done: boolean) => void = () => undefined;
  change.mockImplementationOnce((_input, progress) => new Promise((resolve) => {
    progress(42);
    finish = resolve;
  }));
  await click('Confirm download');
  const sent = change.mock.calls[0]?.[0];
  expect(sent).toMatchObject({ runtime: 'lmstudio', action: 'download', model: input.value, confirmed: true });
  expect(document.body.textContent).toContain(' · 42%');
  await click('Stop tracking');
  expect(cancel).toHaveBeenCalledWith(sent?.requestId);
  finish(false);
  await tick();
  expect(document.body.textContent).toContain('LM Studio may still be working');
  expect(refresh).toHaveBeenCalledOnce();
});

it.each(['Load', 'Unload'])('confirms %s for an LM Studio selection', async (label) => {
  show('@lmstudio/ibm/granite', label === 'Unload');
  expect(document.body.textContent).not.toContain('Delete…');
  change.mockResolvedValueOnce(true);
  await click(label);
  await click('Back');
  expect(change).not.toHaveBeenCalled();
  await click(label);
  await click('Confirm ' + label.toLowerCase());
  expect(change.mock.calls[0]?.[0]).toMatchObject({
    runtime: 'lmstudio', model: 'ibm/granite', action: label.toLowerCase(), confirmed: true,
  });
});

it('reviews disk usage and deletes only the confirmed local Ollama tag', async () => {
  const { changes, refresh } = show('@ollama/sample:7b', false, 4 * 2 ** 30);
  expect(document.body.textContent).toContain('4.0 GiB on disk');
  await changes.run('ollama', 'delete', 'sample:7b');
  await changes.run('lmstudio', 'delete', 'sample:7b', true);
  await click('Delete…');
  expect(document.body.textContent).toContain('Delete sample:7b from Ollama');
  expect(document.body.textContent).toContain('Shared layers');
  await click('Back');
  expect(change).not.toHaveBeenCalled();
  await click('Delete…');
  change.mockResolvedValueOnce(true);
  await click('Confirm delete');
  expect(change).toHaveBeenCalledOnce();
  expect(change.mock.calls[0]?.[0]).toMatchObject({
    runtime: 'ollama', model: 'sample:7b', action: 'delete', confirmed: true,
  });
  expect(document.body.textContent).toContain('Deleted sample:7b');
  expect(refresh).toHaveBeenCalledOnce();
});

it('withdraws delete confirmation when the highlighted model changes', async () => {
  const changes = new RuntimeChanges('https://hub.example', vi.fn());
  const props = $state({ changes, model: '@ollama/first:7b', loaded: false });
  app = mount(RuntimeControls, { target: document.body, props });
  flushSync();
  await click('Delete…');
  props.model = '@ollama/second:7b';
  await tick();
  expect(document.body.textContent).toContain('Selection changed');
  expect(document.body.textContent).not.toContain('Confirm delete');
  await click('Back');
  expect(change).not.toHaveBeenCalled();
});
