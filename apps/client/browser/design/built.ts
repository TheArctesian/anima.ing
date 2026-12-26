import { existsSync, readFileSync } from 'node:fs';
import { extname, join, normalize } from 'node:path';
import { fileURLToPath } from 'node:url';
import { HUB_PORT, LINK_KEY, LOOPBACK, PAGE_PORT } from './ports';
import { standInShell } from './shell';

// Serves `apps/client/build` with the stand-in shell, for `capture.ts`: a built page opens many times faster than one from Vite.

const PORT = 5212;
const build = fileURLToPath(new URL('../../build/', import.meta.url));
const facts = JSON.stringify({ origin: `http://${LOOPBACK}:${String(PORT)}`, port: PAGE_PORT, linkKey: LINK_KEY });
const page = readFileSync(join(build, 'index.html'), 'utf8').replace('<head>', () => `<head><script>(${standInShell.toString()})(${facts})</script>`);
const hub = `${LOOPBACK}:${String(HUB_PORT)}`;

interface Pipe { readonly data: { upstream?: WebSocket; waiting: string[] }; send(text: string): void; close(): void }
declare const Bun: {
  file(path: string): Blob;
  serve(options: {
    hostname: string; port: number;
    fetch(request: Request, server: { upgrade(request: Request, options: object): boolean }): Response | Promise<Response> | undefined;
    websocket: { open(pipe: Pipe): void; message(pipe: Pipe, text: string): void; close(pipe: Pipe): void };
  }): unknown;
};

Bun.serve({
  hostname: LOOPBACK,
  port: PORT,
  fetch(request, server) {
    const { pathname, search } = new URL(request.url);
    if (request.headers.get('upgrade') === 'websocket') {
      const headers = { 'sec-websocket-protocol': 'graphql-transport-ws' };
      return server.upgrade(request, { data: { waiting: [] }, headers }) ? undefined : new Response('', { status: 400 });
    }
    // eslint-disable-next-line no-restricted-globals -- This server passes the call to the design hub; no client code runs here.
    if (pathname === '/graphql' || pathname === '/health') return fetch(`http://${hub}${pathname}${search}`, { method: request.method, headers: request.headers, body: request.body });
    const file = join(build, normalize(pathname));
    if (extname(pathname) !== '' && existsSync(file)) return new Response(Bun.file(file));
    return new Response(page, { headers: { 'content-type': 'text/html; charset=utf-8' } });
  },
  websocket: {
    open(pipe) {
      // eslint-disable-next-line no-restricted-globals -- This server passes the socket to the design hub; no client code runs here.
      const upstream = new WebSocket(`ws://${hub}/graphql`, 'graphql-transport-ws');
      pipe.data.upstream = upstream;
      upstream.addEventListener('open', () => { for (const text of pipe.data.waiting) upstream.send(text); });
      upstream.addEventListener('message', ({ data }) => { pipe.send(String(data)); });
      upstream.addEventListener('close', () => { pipe.close(); });
    },
    message({ data: { upstream, waiting } }, text) {
      // eslint-disable-next-line no-restricted-globals -- This server passes the socket to the design hub; no client code runs here.
      if (upstream?.readyState === WebSocket.OPEN) upstream.send(text);
      else waiting.push(text);
    },
    close({ data }) { data.upstream?.close(); },
  },
});
