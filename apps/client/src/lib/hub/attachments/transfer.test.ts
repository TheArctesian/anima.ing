import { expect, it, vi } from 'vitest';
import { attachmentTransfer } from './transfer';
const address = { origin: 'https://example.test', http: 'https://example.test/graphql', socket: 'wss://example.test/graphql' };
it('keeps edition art in Files and uses the current hub identity for each request', async () => {
  const token = vi.fn(async () => 'test-only');
  const send = vi.fn<typeof fetch>(async () => new Response('ok'));
  const transfer = attachmentTransfer({ address, token, fetch: send });
  const file = new Blob(['sample'], { type: 'image/jpeg' });
  await transfer({ key: 'library', owner: 'book_edition:example', name: 'cover.jpg', file });
  expect(send.mock.calls[0][0]).toBe(
    'https://example.test/files/v1/attachments?owner=book_edition%3Aexample&name=cover.jpg&key=library',
  );
  expect(send.mock.calls[0][1]).toMatchObject({ body: file, method: 'POST', redirect: 'error' });
  const id = crypto.randomUUID();
  await transfer({ id });
  expect(send.mock.calls[1][0]).toBe(address.origin + '/files/v1/attachments/' + id);
  expect(token).toHaveBeenCalledTimes(2);
});
it('refuses missing credentials and invalid identifiers before a request', async () => {
  const send = vi.fn(async () => new Response('ok'));
  const transfer = attachmentTransfer({ address, token: async () => null, fetch: send });
  await expect(transfer({ id: crypto.randomUUID() })).rejects.toThrow();
  const signed = attachmentTransfer({ address, token: async () => 'test-only', fetch: send });
  await expect(signed({ id: '../elsewhere' })).rejects.toThrow();
  expect(send).not.toHaveBeenCalled();
});
