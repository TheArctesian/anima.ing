import { expect, test, type Locator, type Page } from '@playwright/test';
import { contrastRatio } from '../../../../../../design/src/contrast';
import { installDesktopShell } from '../../../gallery/threads/desktop-shell';
import { HUB_ORIGIN } from '../../../synthetic/access';
import { installSyntheticHub } from '../../../synthetic/synthetic-hub';

const thread = '0190f000-0000-7000-8000-000000000096';
const label = 'Deployment evidence for ' + 'regional-release-'.repeat(12) + 'final';
const destination = 'https://example.test/reports/' + '2026/'.repeat(30) + 'final?status=ok';
const details = 'https://example.test/final';
const columns = ['Region', 'Cluster', 'Owner', 'Build', 'Runtime', 'Storage', 'Traffic', 'Checks', 'Reports', 'Health', 'Changes', 'Result'];
const row = (values: string[]) => '| ' + values.join(' | ') + ' |';
const response = [
  `[${label}](${destination})`, '', row(columns), row(columns.map(() => '---')),
  row(['North', 'Primary', 'Ops', 'Ready', 'Local', 'Healthy', 'Normal', 'Passing', 'Filed', 'Good', 'None', `[Details](${details})`]),
].join('\n');

test.use({ viewport: { width: 640, height: 860 } });

async function open(page: Page, touch = false) {
  const context = page.context();
  await installDesktopShell(context, {
    rows: [], threads: {},
    running: [{ id: thread, title: 'Deployment report', program: 'codex', folder: '/work/report', mode: 'ask', started: '@-1', open: [], state: 'idle' }],
    listings: [{ thread, title: 'Deployment report', started_by_anima: true, pinned: true }],
    updates: [
      { thread, seq: 1, change: 'prompt', text: 'Inspect the release', source: 'person' },
      { thread, seq: 2, change: 'said', event: { kind: 'message', text: response, parent: null } },
      { thread, seq: 3, change: 'said', event: { kind: 'turn_ended', outcome: 'completed', source_turn: 'report' } },
    ],
  });
  await page.addInitScript(theme => {
    localStorage.setItem('anima.theme', theme);
    const shell = Reflect.get(window, '__TAURI_INTERNALS__') as { invoke: (name: string, args?: Record<string, unknown>) => Promise<unknown> };
    const invoke = shell.invoke;
    const opened: unknown[] = [];
    Reflect.set(window, 'openedReports', opened);
    shell.invoke = (name, args) => {
      if (name !== 'system_browser_open') return invoke(name, args);
      opened.push(args?.['url']);
      return Promise.resolve(null);
    };
  }, touch ? 'light' : 'dark');
  await (await installSyntheticHub(context)).signIn();
  await page.goto(HUB_ORIGIN + '/code');
  const toggle = page.getByRole('button', { name: /Toggle the thread list/ });
  if (await toggle.getAttribute('aria-pressed') !== 'true') await toggle.click();
  const entry = page.getByRole('button', { name: /^Codex Pinned\. Deployment report / });
  if (touch) await entry.tap();
  else await entry.press('Enter');
  const link = page.getByRole('link', { name: label, exact: true });
  const table = page.getByRole('group', { name: 'Scrollable table' });
  await expect(link).toHaveAttribute('href', destination);
  await expect(table).toBeVisible();
  await page.evaluate(() => document.fonts.ready);
  return { link, table, last: table.getByRole('link', { name: 'Details' }) };
}

const opened = (page: Page) => page.evaluate(() => Reflect.get(window, 'openedReports') as string[]);
const scroll = (table: Locator) => table.evaluate(el => el.scrollLeft);
const capture = (page: Page, name: string) => page.screenshot({ path: test.info().outputPath(name + '.png'), animations: 'disabled', scale: 'css' });

async function indicator(control: Locator) {
  await expect(control).toBeFocused();
  await expect(control).toBeInViewport({ ratio: 1 });
  await expect(control).toHaveCSS('outline-style', 'solid');
  const result = await control.evaluate(el => {
    const css = getComputedStyle(el);
    const canvas = document.createElement('canvas').getContext('2d');
    if (!canvas) throw new Error('Cannot sample focus contrast');
    const paint = (color: string) => {
      canvas.fillStyle = color;
      canvas.fillRect(0, 0, 1, 1);
    };
    const pixel = () => '#' + [...canvas.getImageData(0, 0, 1, 1).data.slice(0, 3)].map(n => n.toString(16).padStart(2, '0')).join('');
    // The system can provide a translucent outline in forced colors. Measure the painted result.
    const layers = [];
    for (let node: Element | null = el; node; node = node.parentElement) layers.unshift(getComputedStyle(node).backgroundColor);
    for (const color of layers) paint(color);
    const background = pixel();
    paint(css.outlineColor);
    return { background, outline: pixel(), visible: el.matches(':focus-visible'), width: parseFloat(css.outlineWidth) };
  });
  expect(result.visible).toBe(true);
  expect(result.width).toBeGreaterThanOrEqual(2);
  expect(contrastRatio(result.background, result.outline)).toBeGreaterThanOrEqual(3);
}

async function keyboard(page: Page, state: string, tab: string) {
  const { link, table, last } = await open(page);
  await expect(link).toHaveCSS('text-decoration-line', 'underline');
  await expect(table.getByRole('columnheader', { name: 'Result' })).toHaveAttribute('scope', 'col');
  await expect(last).toHaveAttribute('href', details);
  expect(await link.evaluate(el => el.getClientRects().length)).toBeGreaterThan(1);
  expect(await table.evaluate(el => el.scrollWidth > el.clientWidth)).toBe(true);
  await table.press('Shift+' + tab);
  await indicator(link);
  await capture(page, state + '-link');
  await page.keyboard.press('Enter');
  await expect.poll(() => opened(page)).toEqual([destination]);
  await page.keyboard.press(tab);
  await indicator(table);
  await page.keyboard.press('ArrowRight');
  await expect.poll(() => scroll(table)).toBeGreaterThan(0);
  await capture(page, state + '-table');
  await page.keyboard.press('ArrowLeft');
  await expect.poll(() => scroll(table)).toBe(0);
  await page.keyboard.press(tab);
  await expect(last).toBeFocused();
  await expect(last).toBeInViewport({ ratio: 1 });
  expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBeLessThanOrEqual(640);
}

for (const mode of ['regular', 'increased contrast', 'forced colors']) {
  test('Markdown link and wide table retain keyboard focus with ' + mode, async ({ page, browserName }) => {
    if (mode === 'increased contrast') {
      await page.emulateMedia({ contrast: 'more' });
      expect(await page.evaluate(() => matchMedia('(prefers-contrast: more)').matches)).toBe(true);
    }
    if (mode === 'forced colors') {
      await page.emulateMedia({ forcedColors: 'active' });
      expect(await page.evaluate(() => matchMedia('(forced-colors: active)').matches)).toBe(true);
    }
    const tab = browserName === 'webkit' && process.platform === 'darwin' ? 'Alt+Tab' : 'Tab';
    await keyboard(page, mode, tab);
    if (mode === 'increased contrast') {
      const header = page.getByRole('columnheader', { name: 'Result' });
      const colors = await header.evaluate(el => {
        const css = getComputedStyle(el);
        return ['--border-subtle', '--text-secondary'].map(name => css.getPropertyValue(name).trim());
      });
      expect(colors[0]).toBeTruthy();
      expect(colors[0]).toBe(colors[1]);
    }
    // WebKit matches the forced-colors query without replacing the page palette.
    if (mode === 'forced colors' && browserName !== 'webkit') {
      const link = page.getByRole('link', { name: label, exact: true });
      expect(await link.evaluate(el => el.parentElement && getComputedStyle(el).color !== getComputedStyle(el.parentElement).color)).toBe(true);
    }
  });
}

// Playwright exposes touch taps on all three engines. Chromium also supports a continuous touch gesture.
async function swipeTable(page: Page, table: Locator) {
  const session = await page.context().newCDPSession(page);
  const rect = await table.boundingBox();
  if (!rect) throw new Error('Missing scrollable table');
  const point = (fraction: number) => [{ x: rect.x + rect.width * fraction, y: rect.y + rect.height / 2 }];
  try {
    await session.send('Input.dispatchTouchEvent', { type: 'touchStart', touchPoints: point(0.9) });
    for (const x of [0.7, 0.5, 0.3, 0.1]) {
      await session.send('Input.dispatchTouchEvent', { type: 'touchMove', touchPoints: point(x) });
    }
    await session.send('Input.dispatchTouchEvent', { type: 'touchEnd', touchPoints: [] });
    await expect.poll(() => scroll(table)).toBeGreaterThan(0);
    expect(await opened(page)).toEqual([destination]);
  } finally {
    await session.detach();
  }
}

test.describe('Touch transcript', () => {
  test.use({ hasTouch: true });
  test('tap the wrapped link and reach the last column without moving the page', async ({ page, browserName }) => {
    const { link, table, last } = await open(page, true);
    await expect(link).toBeInViewport({ ratio: 1 });
    await link.tap();
    await expect.poll(() => opened(page)).toEqual([destination]);
    await expect(last).not.toBeInViewport();
    await capture(page, 'before');
    if (browserName === 'chromium') await swipeTable(page, table);
    await last.tap();
    await expect.poll(() => opened(page)).toEqual([destination, details]);
    await expect(last).toBeInViewport({ ratio: 1 });
    expect(await scroll(table)).toBeGreaterThan(0);
    expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBeLessThanOrEqual(640);
    await capture(page, 'after');
    const target = await last.evaluate(el => {
      const { left, top, width, height } = el.getBoundingClientRect();
      const clear = [0.1, 0.5, 0.9].every(part => el.contains(document.elementFromPoint(left + width / 2, top + height * part)));
      return { clear, size: Math.min(width, height) };
    });
    expect(target.size).toBeGreaterThanOrEqual(44);
    expect(target.clear).toBe(true);
  });
});
