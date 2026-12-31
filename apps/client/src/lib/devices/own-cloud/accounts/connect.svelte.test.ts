// @vitest-environment jsdom
import { flushSync, mount, unmount } from 'svelte';
import { expect, it, vi } from 'vitest';
import type { CloudApi, Provider } from '../api';
import ConnectAccount from './ConnectAccount.svelte';

const GOOGLE: Provider = {
  key: 'google', name: 'Google Cloud',
  fields: [{ key: 'key', label: 'Service account key', secret: true, file: true, required: true, help: 'A JSON key.', link: null, choices: [] }],
};

async function settle(): Promise<void> {
  await new Promise((resolve) => setTimeout(resolve, 0));
  flushSync();
}

it('reads the key file that a provider gives, and a file that is taken away again is not sent (CVM-030)', async () => {
  const connect = vi.fn<CloudApi['connect']>(() => Promise.resolve({ ok: true, value: 'a1' }));
  const target = document.createElement('div');
  document.body.append(target);
  const app = mount(ConnectAccount, { target, props: { api: { connect }, provider: GOOGLE, replaces: null, ondone: vi.fn(), oncancel: vi.fn() } });
  await settle();
  const field = target.querySelector<HTMLInputElement>('input[type="file"]');
  if (field === null) throw new Error('no file field');
  const choose = async (files: File[]): Promise<void> => {
    Object.defineProperty(field, 'files', { value: files, configurable: true });
    field.dispatchEvent(new Event('change', { bubbles: true }));
    await settle();
    await settle();
  };
  const submit = async (): Promise<void> => {
    target.querySelector('form')?.dispatchEvent(new SubmitEvent('submit', { cancelable: true }));
    await settle();
  };
  const text = '{\n  "type": "service_account"\n}';
  const slow = new File(['old'], 'first.json');
  let finish!: (contents: string) => void;
  const pending = new Promise<string>(resolve => { finish = resolve; });
  vi.spyOn(slow, 'text').mockReturnValue(pending);
  await choose([slow]);
  await choose([]);
  finish('stale');
  await settle();
  await submit();
  expect(connect, 'clearing a pending read invalidates its eventual result').not.toHaveBeenCalled();
  expect(target.textContent).not.toContain('first.json');
  await choose([new File([text], 'key.json')]);
  await choose([]);
  await submit();
  expect(connect, 'no file is chosen').not.toHaveBeenCalled();
  await choose([new File([`${text}\n`], 'key.json')]);
  await submit();
  expect(connect).toHaveBeenCalledWith({ provider: 'google', label: '', credentials: [{ key: 'key', value: text }], replaces: null });
  void unmount(app);
});
