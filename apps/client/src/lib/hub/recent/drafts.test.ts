import { IDBFactory } from 'fake-indexeddb';
import { expect, it, vi } from 'vitest';
import { draftStorage, forgetDrafts } from './drafts';
import { indexedRecords } from './indexed';

it('restores encrypted files and text only under the same hub and account', async () => {
  const factory = new IDBFactory();
  const key = 'first';
  const draft = draftStorage(key, factory);
  await draft.save('synthetic prompt', [new File(['hello'], 'example.txt', { type: 'text/plain' })]);
  expect(await draftStorage('second', factory).read()).toBeUndefined();
  const saved = await draftStorage(key, factory).read();
  expect(saved?.text).toBe('synthetic prompt');
  expect(saved?.files[0]?.name).toBe('example.txt');
  expect(await saved?.files[0]?.text()).toBe('hello');
  const rows = indexedRecords<{ key: string; at: number; secret: CryptoKey }>(factory, 'anima-phone-drafts');
  const row = await rows.read(key);
  expect(row?.secret.extractable).toBe(false);
  expect(JSON.stringify(row)).not.toContain('synthetic');
  if (!row) throw new Error('missing encrypted draft');
  await rows.write({ ...row, key: 'other' }, 4);
  await expect(draftStorage('other', factory).read()).rejects.toThrow();
  await draft.save('', []);
  expect(await draft.read()).toBeUndefined();
});

it('expires old drafts and prevents an in-flight write from repopulating a signed-out account', async () => {
  const factory = new IDBFactory();
  vi.stubGlobal('indexedDB', factory);
  try {
    const storage = draftStorage('a', factory);
    await storage.save('a', []);
    const now = Date.now();
    const clock = vi.spyOn(Date, 'now').mockReturnValue(now + 86_400_001);
    expect(await storage.read()).toBeUndefined();
    clock.mockRestore();
    await Promise.all([storage.save('b', []), forgetDrafts()]);
    await storage.save('late', []);
    expect(await draftStorage('a', factory).read()).toBeUndefined();
  } finally {
    vi.restoreAllMocks();
    vi.unstubAllGlobals();
  }
});
