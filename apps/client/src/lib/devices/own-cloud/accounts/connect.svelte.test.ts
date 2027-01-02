// @vitest-environment jsdom
import { flushSync, mount, unmount } from 'svelte';
import { expect, it, vi } from 'vitest';
import type { CloudApi, Provider, Setup } from '../api';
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

const field = (key: string, more: Partial<Provider['fields'][number]> = {}): Provider['fields'][number] => ({ key, label: key, secret: true, file: false, required: true, pasted: true, help: '', link: null, choices: [], ...more });
const way = (more: Partial<Setup> = {}): Setup => ({ choice: null, page: 'https://example.com/keys', steps: ['Copy all.'], rights: ['read'], command: null, ...more });

function show(provider: Provider) {
  const connect = vi.fn<CloudApi['connect']>(() => Promise.resolve({ ok: true, value: 'a1' }));
  const ondone = vi.fn();
  const target = document.createElement('div');
  document.body.append(target);
  const app = mount(ConnectAccount, { target, props: { api: { connect }, provider, replaces: null, ondone } });
  flushSync();
  const paste = async (text: string): Promise<void> => {
    const event = new Event('paste', { bubbles: true, cancelable: true });
    Object.defineProperty(event, 'clipboardData', { value: { getData: () => text } });
    target.querySelector('input[type="password"]')?.dispatchEvent(event);
    await settle();
    await settle();
  };
  return { connect, ondone, target, paste, close: () => void unmount(app) };
}

it('tests a whole paste at once, sends it with its lines and never shows it (CVM-036)', async () => {
  const keys = { key: 'ovhcloud', name: 'OVHcloud', fields: [field('endpoint', { secret: false, pasted: false, choices: [{ value: 'eu', label: 'Europe' }, { value: 'us', label: 'United States' }] }), field('one'), field('two')], setups: [way({ choice: 'eu' }), way({ choice: 'us', page: 'https://example.com/us' })] };
  const { connect, ondone, target, paste, close } = show(keys);
  target.querySelector<HTMLInputElement>('input[type="radio"][value="us"]')?.click();
  flushSync();
  expect(target.querySelector('a')?.href, 'the page of the region').toBe('https://example.com/us');
  await paste('one\nsecret-1\ntwo\nsecret-2');
  expect(connect).toHaveBeenCalledExactlyOnceWith({ provider: 'ovhcloud', label: '', credentials: [{ key: 'endpoint', value: 'us' }], replaces: null, pasted: 'one\nsecret-1\ntwo\nsecret-2' });
  expect(target.innerHTML).not.toContain('secret-1');
  expect(ondone).toHaveBeenCalledWith('a1');
  close();
});

it('waits for the address that the paste does not give (CVM-036)', async () => {
  const { connect, target, paste, close } = show({ key: 'proxmox', name: 'Proxmox VE', fields: [field('url', { secret: false, pasted: false }), field('token')], setups: [way({ page: null, command: 'pveum user add' })] });
  target.querySelector<HTMLButtonElement>('button[aria-label="Show the command"]')?.click();
  flushSync();
  expect(target.textContent, 'a person can read the command before it runs').toContain('pveum user add');
  await paste('{"value":"x"}');
  expect(connect).not.toHaveBeenCalled();
  const url = target.querySelector<HTMLInputElement>('input[type="text"]');
  if (url === null) throw new Error('no address');
  url.value = 'https://pve:8006';
  url.dispatchEvent(new Event('input', { bubbles: true }));
  flushSync();
  target.querySelector('form')?.dispatchEvent(new SubmitEvent('submit', { cancelable: true }));
  await settle();
  expect(connect).toHaveBeenCalledWith(expect.objectContaining({ pasted: '{"value":"x"}', credentials: [{ key: 'url', value: 'https://pve:8006' }] }));
  close();
});

it('tests a pasted token at once also when a second place can take it, whose tick is above the field (CVM-036, ITG-015)', async () => {
  const connect = vi.fn<CloudApi['connect']>(() => Promise.resolve({ ok: true, value: 'a1' }));
  const save = vi.fn(() => Promise.resolve());
  const target = document.createElement('div');
  document.body.append(target);
  const provider: Provider = { key: 'vultr', name: 'Vultr', fields: [field('api_key')], setups: [way()] };
  const app = mount(ConnectAccount, { target, props: { api: { connect }, provider, replaces: null, ondone: vi.fn(), also: { label: 'Also here', save } } });
  flushSync();
  const [tick, key] = [target.querySelector<HTMLInputElement>('input[type="checkbox"]'), target.querySelector<HTMLInputElement>('input[type="password"]')];
  if (tick === null || key === null) throw new Error('no fields');
  expect(tick.compareDocumentPosition(key)).toBe(Node.DOCUMENT_POSITION_FOLLOWING);
  tick.click();
  const event = new Event('paste', { bubbles: true, cancelable: true });
  Object.defineProperty(event, 'clipboardData', { value: { getData: () => 'fake-key\n' } });
  key.dispatchEvent(event);
  await settle();
  await settle();
  expect(connect).toHaveBeenCalledOnce();
  expect(save).toHaveBeenCalledExactlyOnceWith({ api_key: 'fake-key' });
  void unmount(app);
});

it('takes the key from the clipboard with one press, and says how to paste when the system does not permit it (CVM-036)', async () => {
  const readText = vi.fn(() => Promise.reject(new Error('refused')));
  vi.stubGlobal('navigator', { clipboard: { readText } });
  const { connect, target, close } = show({ key: 'vultr', name: 'Vultr', fields: [field('api_key')], setups: [way()] });
  const press = async () => {
    [...target.querySelectorAll('button')].find((one) => one.textContent.trim() === 'Paste')?.click();
    await settle();
    await settle();
  };
  await press();
  expect(connect).not.toHaveBeenCalled();
  expect(target.textContent).toContain('Paste in the field');
  readText.mockImplementation(() => Promise.resolve('fake-key') as Promise<never>);
  await press();
  expect(connect).toHaveBeenCalledExactlyOnceWith({ provider: 'vultr', label: '', credentials: [{ key: 'api_key', value: 'fake-key' }], replaces: null });
  close();
  vi.unstubAllGlobals();
});
