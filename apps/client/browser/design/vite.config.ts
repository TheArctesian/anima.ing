import { sveltekit } from '@sveltejs/kit/vite';
import { defineConfig, type Plugin } from 'vite';
import { HUB_PORT, LINK_KEY, LOOPBACK, PAGE_ORIGIN, PAGE_PORT } from './ports.ts';
import { standInShell } from './shell.ts';

const FETCHED_HERE = 'x-anima-design';
/** The window buttons that macOS draws over the bar; the page keeps room for them and must be judged with them. */
// eslint-disable-next-line no-restricted-syntax -- macOS draws these colours, not the client.
const WINDOW_BUTTONS = `<style>html[data-titlebar='overlay']::before { content: ''; position: fixed; inset: 13px auto auto 17px; z-index: 9999; inline-size: 52px; block-size: 12px; pointer-events: none;
  background: radial-gradient(circle at 6px 6px, #ff5f57 5.5px, transparent 6px), radial-gradient(circle at 26px 6px, #febc2e 5.5px, transparent 6px), radial-gradient(circle at 46px 6px, #28c840 5.5px, transparent 6px); }</style>`;

/** `DESIGN_SHELL=web` leaves the shell out, which shows the web client. */
function desktopShell(): Plugin {
  const facts = JSON.stringify({ origin: PAGE_ORIGIN, port: PAGE_PORT, linkKey: LINK_KEY });
  return {
    name: 'anima-design-shell',
    configureServer(server) {
      server.middlewares.use((request, response, next) => {
        const isPage = request.headers.accept?.includes('text/html') === true && request.headers[FETCHED_HERE] === undefined;
        if (!isPage) {
          next();
          return;
        }
        const read = async (): Promise<void> => {
          // eslint-disable-next-line no-restricted-globals -- The development server reads its own page; no client code runs here.
          const page = await fetch(`${PAGE_ORIGIN}${request.url ?? '/'}`, { headers: { accept: 'text/html', [FETCHED_HERE]: '1' } });
          const html = await page.text();
          response.writeHead(page.status, { 'content-type': 'text/html; charset=utf-8', 'cache-control': 'no-store' });
          response.end(html.replace('<head>', () => `<head><script>(${standInShell.toString()})(${facts})</script>${WINDOW_BUTTONS}`));
        };
        read().catch(next);
      });
    },
  };
}

const hub = { target: `http://${LOOPBACK}:${String(HUB_PORT)}`, ws: true };

export default defineConfig({
  plugins: [...(process.env.DESIGN_SHELL === 'web' ? [] : [desktopShell()]), sveltekit()],
  server: { host: LOOPBACK, port: PAGE_PORT, strictPort: true, proxy: { '/graphql': hub, '/health': hub } },
});
