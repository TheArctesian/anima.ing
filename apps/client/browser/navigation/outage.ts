import type { Page } from '@playwright/test';

/** Let the session answer before simulating the outage. A late success clears the warning. */
export async function disconnectAfterSession(page: Page, reachable = () => false) {
  const session = /query\s+Me\b/;
  const answered = page.waitForResponse(response => response.url().endsWith('/graphql') &&
    session.test(response.request().postData() ?? '')).then(response => response.finished());
  await page.route('**/graphql', async route => {
    if (reachable() || session.test(route.request().postData() ?? '')) return route.fallback();
    await answered;
    await route.abort('connectionfailed');
  });
  await page.routeWebSocket(url => url.pathname === '/graphql', async socket => {
    await answered;
    await socket.close({ code: 1006 });
  });
}
