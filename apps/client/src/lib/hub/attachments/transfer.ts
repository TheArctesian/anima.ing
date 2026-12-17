import type { HubAddress } from '../address';
import { readToken, type TokenProvider } from '../request';

type FileRequest = { id: string } | { owner: string; name: string; key: string; file: Blob };
export type Transfer = (operation: FileRequest) => Promise<Blob>;

/** FIL-001 uses the signed-in hub's binary endpoint. Never follow a redirect with the operator's token. */
export function attachmentTransfer(http: { address: HubAddress; token: TokenProvider; fetch: typeof fetch }): Transfer {
  return async (operation) => {
    const auth = await readToken(http.token, http.address);
    if (!auth.ok || !auth.value) throw new Error('Sign in to use attachments.');
    const headers = { authorization: 'Bearer ' + auth.value };
    const url = new URL('/files/v1/attachments', http.address.origin);
    let body: Blob | undefined;
    if ('id' in operation) {
      if (!/^[0-9a-f-]{36}$/i.test(operation.id)) throw new Error('Invalid attachment.');
      url.pathname += '/' + operation.id;
    } else {
      const { owner, name, key, file } = operation;
      url.search = new URLSearchParams({ owner, name, key }).toString();
      body = file;
    }
    const response = await http.fetch(url.href, {
      method: body ? 'POST' : 'GET',
      headers,
      body,
      redirect: 'error',
      cache: 'no-store',
      signal: AbortSignal.timeout(30000),
    });
    if (!response.ok) throw new Error('Attachment unavailable.');
    return response.blob();
  };
}
