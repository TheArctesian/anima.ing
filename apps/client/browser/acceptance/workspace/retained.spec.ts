import { expect, test, type Locator, type Page } from '@playwright/test';
import { installDesktopShell } from '../../gallery/threads/desktop-shell';
import { HUB_ORIGIN } from '../../synthetic/access';
import { installSyntheticHub } from '../../synthetic/synthetic-hub';

const thread = '0190f000-0000-7000-8000-000000000084';
const session = '0190f000-0000-7000-8000-000000000085';
const title = 'Check release history';
const output = 'Build failed\n' + 'missing-setting/'.repeat(18) + 'end';
const source = 'const settings = "' + 'release/'.repeat(26) + '";';
const excerpt = {
  format: 'codex_retained', session, limited: true,
  turns: [{ sourceTurn: 'saved-turn', entries: [
    { kind: 'prompt', text: 'Review **settings** before release.' },
    { kind: 'tool', tool: { name: 'patch', kind: 'edit', summary: 'Settings file', patch: ' context\n-old value\n+new value' } },
    { kind: 'tool', tool: { name: 'command', kind: 'command', summary: 'Build check', failed: true, output } },
    { kind: 'tool', tool: { name: 'read', kind: 'read', summary: 'Read notes', input: '<button>Literal input</button>' } },
    { kind: 'reply', text: '## Release plan\n\n- Set defaults\n- Check settings\n\n```ts\n' + source + '\n```' },
    { kind: 'turn_end' },
  ] }],
};

async function setup(page: Page, touch: boolean): Promise<void> {
  await installDesktopShell(page.context(), {
    rows: [], threads: {},
    running: [{ id: thread, title, session, program: 'codex', folder: '/work/release', state: 'idle', mode: 'ask', started: '@-1', open: [] }],
    listings: [{ thread, title, started_by_anima: true, pinned: true }],
    updates: [{ thread, seq: 11, change: 'prompt', text: 'Current request', source: 'person' }],
  });
  await (await installSyntheticHub(page.context())).signIn();
  await page.goto(`${HUB_ORIGIN}/code`);
  await page.evaluate(({ excerpt, thread }) => {
    interface Args { action?: { call: string; thread: string }; id?: string; retained?: boolean; retainedProvider?: string }
    const shell = Reflect.get(window, '__TAURI_INTERNALS__') as { invoke: (name: string, args?: Args) => Promise<unknown> };
    const invoke = shell.invoke;
    const reads: Args[] = [];
    let attempts = 0;
    Reflect.set(window, '__retainedReads', reads);
    shell.invoke = (name, args) => {
      if (name === 'agent_runner_call' && args?.action?.call === 'earlier' && args.action.thread === thread) {
        if (++attempts === 1) return Promise.reject(new Error('Runner unavailable'));
        return Promise.resolve({ outcome: 'earlier', updates: [] });
      }
      if (name !== 'agent_thread_read' || !args?.retained) return invoke(name, args);
      reads.push(args);
      if (reads.length === 1) return new Promise(resolve => {
        window.addEventListener('release-invalid', () => resolve({ ...excerpt, session: 'different-session' }), { once: true });
      });
      return Promise.resolve(excerpt);
    };
  }, { excerpt, thread });
  if (touch) await page.getByRole('button', { name: /Toggle the thread list/u }).tap();
  const row = page.getByRole('button', { name: /Codex Pinned\. Check release history/u });
  if (touch) await row.tap();
  else await row.press('Enter');
  await expect(page.getByText('Current request', { exact: true })).toBeVisible();
}

async function toggle(control: Locator, touch: boolean): Promise<void> {
  if (touch) {
    await expect(control).toBeVisible();
    expect((await control.boundingBox())?.height).toBeGreaterThanOrEqual(44);
    await control.tap();
  } else await control.press('Enter');
}

async function recover(page: Page, touch: boolean): Promise<Locator> {
  await expect(page.getByText('The thread runner did not answer.')).toBeVisible();
  await toggle(page.getByRole('button', { name: 'Try again', exact: true }), touch);
  const summary = page.getByText('View local Codex session file', { exact: true });
  await toggle(summary, touch);
  await expect(page.getByText('Reading the local session file…')).toBeVisible();
  await page.evaluate(() => window.dispatchEvent(new Event('release-invalid')));
  await expect(page.getByText('The local session file could not be verified or read.')).toBeVisible();
  await expect(page.getByText('Release plan')).toHaveCount(0);
  await expect(page.getByText('Build check')).toHaveCount(0);
  await page.screenshot({ path: test.info().outputPath('failed.png'), animations: 'disabled' });
  await toggle(summary, touch);
  await toggle(summary, touch);
  await expect(page.getByText('This excerpt ends at the last completed turn verified within the read limits.')).toBeVisible();
  const saved = page.locator('details').filter({ has: summary });
  await expect(saved.getByRole('heading', { name: 'Release plan' })).toBeVisible();
  await expect(saved.getByRole('listitem')).toHaveText(['Set defaults', 'Check settings']);
  await expect(saved.locator('strong')).toHaveText('settings');
  return saved;
}

async function pan(control: Locator, touch: boolean): Promise<void> {
  await control.scrollIntoViewIfNeeded();
  await expect(control).toBeInViewport();
  expect(await control.evaluate(el => el.scrollWidth > el.clientWidth)).toBe(true);
  if (touch) return;
  await control.focus();
  await expect(control).toBeFocused();
  await control.press('ArrowRight');
  await expect.poll(() => control.evaluate(el => el.scrollLeft)).toBeGreaterThan(0);
  await control.press('ArrowLeft');
  await expect.poll(() => control.evaluate(el => el.scrollLeft)).toBe(0);
}

async function inspectTools(saved: Locator, touch: boolean): Promise<void> {
  const tools = saved.locator('details');
  await expect(tools).toHaveCount(3);
  await expect(tools.first().locator('pre')).toBeHidden();
  await expect(tools.first()).toContainText('+1 −1');
  await expect(tools.nth(1)).toContainText('Failed');
  for (const label of ['Settings file', 'Build check', 'Read notes']) {
    await toggle(saved.locator('summary').filter({ hasText: label }), touch);
  }
  await expect(tools.first().locator('pre span')).toHaveText(['context', '-old value', '+new value']);
  expect(await tools.first().locator('pre').textContent()).toBe(' context\n-old value\n+new value\n');
  await expect(tools.nth(1).locator('pre')).toHaveText(output);
  await expect(tools.last().locator('pre')).toHaveText('<button>Literal input</button>');
  await expect(saved.getByRole('button', { name: 'Literal input' })).toHaveCount(0);
  await expect(saved.locator('pre code')).toHaveText(source);
  expect(await saved.evaluate(el => getComputedStyle(el).textAlign)).toMatch(/^(start|left)$/u);
  const conversation = saved.page().getByRole('region', { name: 'Conversation' });
  expect(await conversation.evaluate(el => el.scrollWidth <= el.clientWidth)).toBe(true);
  await pan(saved.getByRole('group', { name: 'Build check', exact: true }), touch);
  await saved.page().screenshot({ path: test.info().outputPath('tools.png'), animations: 'disabled' });
  await pan(saved.getByRole('group', { name: 'Code', exact: true }), touch);
  await saved.page().screenshot({ path: test.info().outputPath('markdown.png'), animations: 'disabled' });
}

for (const viewport of [{ width: 1280, height: 800 }, { width: 390, height: 844 }, { width: 320, height: 680 }]) {
  const touch = viewport.width < 640;
  test.describe(`Retained Code history at ${String(viewport.width)}px`, () => {
    test.use({ viewport, hasTouch: touch });
    for (const theme of ['dark', 'light']) {
      test(`reject mismatched history then inspect verified tools and Markdown in ${theme}`, async ({ page }) => {
        await page.addInitScript(choice => localStorage.setItem('anima.theme', choice), theme);
        await page.emulateMedia({ reducedMotion: theme === 'light' ? 'reduce' : 'no-preference' });
        await setup(page, touch);
        const saved = await recover(page, touch);
        await inspectTools(saved, touch);
        const request = { id: session, retained: true, retainedProvider: 'codex' };
        expect(await page.evaluate(() => Reflect.get(window, '__retainedReads'))).toEqual([request, request]);
      });
    }
  });
}
