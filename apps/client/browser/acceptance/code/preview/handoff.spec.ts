import { createHash } from 'node:crypto';
import { readFileSync } from 'node:fs';
import type { BrowserContext, Page } from '@playwright/test';
import { HUB_ORIGIN } from '../../../synthetic/access';
import { expect, test } from '../../../test-hub';

// Firefox otherwise requests an implicit favicon even though these documents contain no images.
test.use({ launchOptions: { firefoxUserPrefs: { 'browser.chrome.site_icons': false } } });

const PREVIEW = 'https://workspace.annex.example';
const CONNECT = PREVIEW + '/.anima/connect';
const HANDOFF = PREVIEW + '/.anima/handoff';
const TOKEN = 'x'.repeat(43);
const FAILURE = 'Preview could not open. Return to Code and prepare it again.';

function source(file: string) {
  return readFileSync(new URL('../../../../../../crates/hub/src/fleet/' + file, import.meta.url), 'utf8');
}

function extract(text: string, pattern: RegExp) {
  const value = pattern.exec(text)?.[1];
  if (!value) throw new Error('Preview response template changed: ' + String(pattern));
  return value;
}

// Exercise the hub's actual inline scripts under their response policies. The Rust tests own redemption and cookies.
function documents() {
  const launch = source('code_previews/bootstrap.rs');
  const handoff = source('code_previews.rs');
  const origins = extract(source('access/origin.rs'), /const CLIENT_ORIGINS: .*? = (\[.*?\]);/);
  const desktop: unknown = JSON.parse(origins);
  if (!Array.isArray(desktop) || desktop.length !== 2) throw new Error('Unexpected desktop origins');
  const script = extract(launch, /let script = format!\(\s*r"([^"]+)"/)
    .replaceAll('{{', '{').replaceAll('}}', '}').replace('{allowed}', JSON.stringify([HUB_ORIGIN, ...desktop]));
  const bootstrap = extract(launch, /Html\(format!\("([^"]+)"\)/).replace('{script}', script);
  const policy = extract(launch, /let policy = format!\(\s*"([^"]+)"/)
    .replace('{hash}', createHash('sha256').update(script).digest('base64'));
  const landing = extract(handoff, /axum::response::Html\("([^"]+)"\)/);
  const redirect = extract(handoff, /CONTENT_SECURITY_POLICY, HeaderValue::from_static\("([^"]+)"\)/);
  return { bootstrap, policy, landing, redirect };
}

function documentResponse(body: string, policy: string) {
  return { body, contentType: 'text/html; charset=utf-8', headers: { 'Content-Security-Policy': policy } };
}

async function installPreview(context: BrowserContext, outcome: 'accepted' | 'refused' | 'offline' | 'landing' | 'timeout') {
  const { bootstrap, policy, landing, redirect } = documents();
  const posts: string[] = [];
  await context.route(CONNECT, route => route.fulfill(documentResponse(bootstrap, policy)));
  await context.route(PREVIEW + '/', route => route.fulfill({ contentType: 'text/plain', body: 'Workspace' }));
  await context.route(HANDOFF, route => {
    const request = route.request();
    if (outcome === 'landing') {
      expect(request.method()).toBe('GET');
      return route.fulfill(documentResponse(landing, redirect));
    }
    expect(request.method()).toBe('POST');
    expect(request.headers()['content-type']).toContain('application/x-www-form-urlencoded');
    posts.push(request.postData() ?? '');
    if (outcome === 'refused') return route.fulfill({ status: 401, body: '' });
    if (outcome === 'offline') return route.abort('failed');
    return route.fulfill(documentResponse(landing, redirect));
  });
  return posts;
}

async function openFromHub(page: Page) {
  await page.goto('/health');
  const popup = page.waitForEvent('popup');
  await page.evaluate(({ url, token }) => {
    const origin = new URL(url).origin;
    const child = window.open(url, '_blank');
    if (!child) throw new Error('Missing preview window');
    window.addEventListener('message', (event: MessageEvent<{ type?: string }>) => {
      if (event.source !== child || event.origin !== origin || event.data.type !== 'anima-preview-ready') return;
      child.postMessage({ type: 'anima-preview-open', token }, origin);
    });
  }, { url: CONNECT, token: TOKEN });
  return popup;
}

async function visible(page: Page, text: string) {
  await expect(page.locator('body')).toHaveText(text, { useInnerText: true });
  expect(await page.evaluate(() => document.documentElement.scrollWidth <= document.documentElement.clientWidth)).toBe(true);
}

for (const width of [390, 1440]) {
  test.describe('Code preview handoff at ' + String(width) + 'px', () => {
    test.use({ viewport: { width, height: 844 } });

    test('shows progress for a minute then explains how to retry', async ({ page, context, watch }, info) => {
      const posts = await installPreview(context, 'timeout');
      await page.clock.install();
      await page.goto(CONNECT);
      await visible(page, 'Opening preview…');
      await page.clock.fastForward(59_000);
      await visible(page, 'Opening preview…');
      await page.clock.fastForward(1100);
      await visible(page, FAILURE);
      expect(posts).toEqual([]);
      expect(watch.cspViolations).toEqual([]);
      expect(watch.pageErrors).toEqual([]);
      // WebKit's screenshot synchronisation injects a style tag. Check the document before that happens.
      await page.screenshot({ path: info.outputPath('timeout.png') });
    });

    for (const outcome of ['accepted', 'refused', 'offline'] as const) {
      test('handles a preview handoff that is ' + outcome, async ({ page, context }) => {
        const posts = await installPreview(context, outcome);
        const preview = await openFromHub(page);
        if (outcome === 'accepted') {
          await expect(preview).toHaveURL(PREVIEW + '/');
          await visible(preview, 'Workspace');
        } else {
          await visible(preview, FAILURE);
          await expect(preview).toHaveURL(CONNECT);
        }
        expect(await preview.evaluate(() => window.opener === null)).toBe(true);
        expect(posts).toEqual(['token=' + TOKEN]);
      });
    }

    test('the redeemed document navigates directly to the workspace', async ({ page, context, watch }) => {
      await installPreview(context, 'landing');
      await page.goto(HANDOFF, { waitUntil: 'commit' });
      await expect(page).toHaveURL(PREVIEW + '/');
      await visible(page, 'Workspace');
      expect(watch.cspViolations).toEqual([]);
    });
  });

  test.describe('Code preview without JavaScript at ' + String(width) + 'px', () => {
    test.use({ javaScriptEnabled: false, viewport: { width, height: 844 } });

    test('the keyboard activates the workspace link', async ({ page, context }, info) => {
      await installPreview(context, 'landing');
      await page.goto(HANDOFF);
      const link = page.getByRole('link', { name: 'Open preview', exact: true });
      await expect(link).toHaveAttribute('href', '/');
      await page.keyboard.press('Tab');
      if (!await link.evaluate(node => node === document.activeElement)) await page.keyboard.press('Alt+Tab');
      await expect(link).toBeFocused();
      await page.screenshot({ path: info.outputPath('fallback.png') });
      await page.keyboard.press('Enter');
      await expect(page).toHaveURL(PREVIEW + '/');
      await visible(page, 'Workspace');
    });
  });
}
