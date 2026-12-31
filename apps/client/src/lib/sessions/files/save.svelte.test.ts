// @vitest-environment jsdom
import { flushSync, mount, unmount } from 'svelte';
import { afterEach, expect, it, vi } from 'vitest';
import type { FilesApi } from './api';
import FilesPanel from './FilesPanel.svelte';
import { settle } from './link/fake/link.fixture';
import { FAKE_FILES_SOCKET, FakeFilesSocket } from './link/fake/socket.fixture';
import { HOME, button, click, entry, status } from './panel.fixture';

let app: ReturnType<typeof mount> | undefined;
let stop: AbortController | undefined;
afterEach(async () => {
  stop?.abort();
  vi.unstubAllGlobals();
  if (app) await unmount(app);
  app = undefined;
  FakeFilesSocket.reset();
  document.body.replaceChildren();
});

// Keep the panel's default saveBlob path. Only the browser's object URL store
// and the final navigation are synthetic, so no file is written.
function captureDownloads() {
  const blobs: Blob[] = [];
  const actions: string[] = [];
  const clicks: { name: string; hidden: HTMLAnchorElement['hidden']; attached: boolean }[] = [];
  vi.stubGlobal('URL', class extends URL {
    static override createObjectURL(blob: Blob): string {
      const url = 'blob:sample-' + String(blobs.push(blob));
      actions.push('create ' + url);
      return url;
    }
    static override revokeObjectURL(url: string): void {
      actions.push('revoke ' + url);
    }
  });
  stop = new AbortController();
  document.addEventListener('click', event => {
    const link = event.target;
    if (!(link instanceof HTMLAnchorElement)) return;
    event.preventDefault();
    clicks.push({ name: link.download, hidden: link.hidden, attached: link.isConnected });
    actions.push('click ' + link.href);
  }, { signal: stop.signal });
  return { blobs, actions, clicks };
}

async function openPanel() {
  const api: FilesApi = {
    openFiles: async sessionId => ({ ok: true, value: { sessionId, token: 'sample', tunnelPath: '/files', expiresAt: '2030-01-01T00:00:00Z' } }),
  };
  app = mount(FilesPanel, { target: document.body, props: { sessionId: 'sample', api, origin: 'https://hub.invalid', WebSocket: FAKE_FILES_SOCKET } });
  await settle();
  const socket = FakeFilesSocket.latest();
  socket.open();
  await settle();
  socket.text({ type: 'entries', path: HOME, entries: [entry('.résumé 1.txt', 'file', 3), entry('empty.bin', 'file', 0)] });
  await settle();
  flushSync();
  return socket;
}

async function finish(socket: FakeFilesSocket) {
  socket.text({ type: 'done' });
  await settle();
  flushSync();
}

it('RA-032: a completed transfer clicks one hidden download with the safe name and releases its URL', async () => {
  const { actions, blobs, clicks } = captureDownloads();
  const socket = await openPanel();
  await click(button(document.body, 'Download .résumé 1.txt'));
  expect(socket.messages().at(-1)).toEqual({ type: 'download', path: HOME + '/.résumé 1.txt' });
  socket.text({ type: 'download', size: 3 });
  socket.bytes(2, 7);
  socket.bytes(1, 9);
  await settle();
  expect(actions).toEqual([]);
  await finish(socket);
  expect(clicks).toEqual([{ name: 'résumé 1.txt', hidden: true, attached: true }]);
  expect([...new Uint8Array(await blobs[0].arrayBuffer())]).toEqual([7, 7, 9]);
  expect(actions).toEqual(['create blob:sample-1', 'click blob:sample-1', 'revoke blob:sample-1']);
  expect(document.querySelector('a[download]')).toBeNull();
  expect(status(document.body)).toBe('Downloaded.');
});

it('RA-032: cancelling a partial file produces no download and repeated empty downloads use distinct URLs', async () => {
  const { actions, blobs, clicks } = captureDownloads();
  const socket = await openPanel();
  await click(button(document.body, 'Download .résumé 1.txt'));
  socket.text({ type: 'download', size: 3 });
  socket.bytes(1);
  await click(button(document.body, 'Cancel'));
  await finish(socket);
  expect(status(document.body)).toBe('Transfer cancelled.');
  expect(actions).toEqual([]);
  for (let attempt = 0; attempt < 2; attempt++) {
    await click(button(document.body, 'Download empty.bin'));
    socket.text({ type: 'download', size: 0 });
    await finish(socket);
    expect(document.querySelector('a[download]')).toBeNull();
  }
  expect(clicks.map(link => link.name)).toEqual(['empty.bin', 'empty.bin']);
  expect(blobs.map(blob => blob.size)).toEqual([0, 0]);
  expect(actions).toEqual([
    'create blob:sample-1', 'click blob:sample-1', 'revoke blob:sample-1',
    'create blob:sample-2', 'click blob:sample-2', 'revoke blob:sample-2',
  ]);
});

it('RA-032: refusal leaves focus on Download and a successful retry replaces the error', async () => {
  const { actions } = captureDownloads();
  const socket = await openPanel();
  const download = button(document.body, 'Download empty.bin');
  const notice = document.querySelector('.status[role="status"]');
  download.focus();
  await click(download);
  expect(download.getAttribute('aria-disabled')).toBe('true');
  socket.text({ type: 'refused', reason: 'DENIED' });
  await settle();
  flushSync();
  expect(notice?.textContent).toBe('The device did not allow that.');
  expect(actions).toEqual([]);
  expect(document.activeElement).toBe(download);
  expect(download.getAttribute('aria-disabled')).toBe('false');
  await click(download);
  socket.text({ type: 'download', size: 0 });
  await finish(socket);
  expect(notice?.textContent).toBe('Downloaded.');
  expect(document.activeElement).toBe(download);
  expect(actions).toEqual(['create blob:sample-1', 'click blob:sample-1', 'revoke blob:sample-1']);
});
