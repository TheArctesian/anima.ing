import type { BrowserContext } from '@playwright/test';
import { expect, test } from '../../../test-hub';
import { installDesktopShell } from '../../../gallery/threads/desktop-shell';

const thread = '0190f000-0000-7000-8000-000000000084';
const title = 'Inspect failing checks';
const command = 'bun test reports';
const diagnostic = 'FAIL <button>Expected a report</button> at /' + 'project/'.repeat(30) + 'summary.ts';
const output = [...Array.from({ length: 80 }, (_, i) => 'Check ' + String(i + 1)), diagnostic].join('\n');
const calls = [
  { kind: 'tool_call', id: 'one', name: 'Bash', input: JSON.stringify({ command: 'git status' }) },
  { kind: 'tool_output', id: 'one', output: 'Clean', failed: false },
  { kind: 'tool_call', id: 'two', name: 'Bash', input: JSON.stringify({ command }) },
  { kind: 'tool_output', id: 'two', output, failed: true },
  { kind: 'message', text: 'The report check failed.', parent: null },
  { kind: 'turn_ended', outcome: 'completed', source_turn: 'checks-ended' },
];

async function install(context: BrowserContext) {
  await installDesktopShell(context, {
    rows: [], threads: {},
    running: [{ id: thread, title, program: 'codex', folder: '/work/checks', state: 'idle', mode: 'ask', started: '@-1', open: [] }],
    listings: [{ thread, title, started_by_anima: true, pinned: true }],
    updates: [
      { thread, seq: 1, change: 'prompt', text: 'Inspect the report.', source: 'person' },
      ...calls.map((event, index) => ({ thread, seq: index + 2, change: 'said', event })),
    ],
  });
}

test.use({ signedIn: true, viewport: { width: 1024, height: 800 } });

for (const theme of ['dark', 'light'] as const) {
  test('DS-10: inspect the failed command inside a completed work log by keyboard in ' + theme, async ({ page, context, browserName, watch }, info) => {
    await install(context);
    await page.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
    await page.emulateMedia({ colorScheme: theme, reducedMotion: theme === 'dark' ? 'no-preference' : 'reduce' });
    await page.goto('/code');
    const inbox = page.getByRole('button', { name: /Toggle the thread list/ });
    if (await inbox.getAttribute('aria-pressed') !== 'true') await inbox.press('Enter');
    await page.getByRole('button', { name: /^Codex Pinned\. Inspect failing checks/ }).press('Enter');
    const draft = page.getByRole('form', { name: 'Composer', exact: true }).getByRole('textbox');
    await draft.fill('Keep this draft.');
    const lane = page.getByRole('region', { name: 'Conversation', exact: true });
    const tab = browserName === 'webkit' && process.platform === 'darwin' ? 'Alt+Tab' : 'Tab';
    await lane.getByRole('button', { name: /^Worked/ }).press('Enter');
    const group = lane.getByRole('button', { name: 'Ran 2 commands, tool call failed' });
    await page.keyboard.press(tab);
    await expect(group).toBeFocused();
    await page.keyboard.press('Space');
    const list = lane.getByRole('region', { name: 'Tool calls' });
    const failed = list.getByRole('button', { name: command + ', tool call failed' });
    await page.keyboard.press(tab);
    await expect(list).toBeFocused();
    await page.keyboard.press(tab);
    await expect(list.getByRole('button', { name: 'git status' })).toBeFocused();
    await page.keyboard.press(tab);
    await expect(failed).toBeFocused();
    await page.keyboard.press('Enter');
    const log = list.getByRole('group', { name: 'Tool output' });
    await page.keyboard.press(tab);
    await expect(log).toBeFocused();
    await expect(log).toHaveText(output);
    await expect(log.getByRole('button')).toHaveCount(0);
    await page.screenshot({ path: info.outputPath('start.png'), scale: 'css', animations: 'disabled' });
    await expect(log).toBeInViewport({ ratio: 1 });
    await expect(log).toHaveCSS('outline-style', 'solid');
    expect(await log.evaluate(el => el.scrollWidth <= el.clientWidth && el.scrollHeight > el.clientHeight)).toBe(true);
    await page.keyboard.press('End');
    await expect.poll(() => log.evaluate(node => node.scrollHeight - node.scrollTop - node.clientHeight)).toBeLessThanOrEqual(1);
    await page.screenshot({ path: info.outputPath('end.png'), scale: 'css', animations: 'disabled' });
    const answer = lane.getByText('The report check failed.', { exact: true });
    await expect(list.getByText('Failed', { exact: true })).toBeInViewport({ ratio: 1 });
    await expect(answer).toBeInViewport({ ratio: 1 });
    const bottom = await list.evaluate(el => el.getBoundingClientRect().bottom);
    expect(bottom).toBeLessThanOrEqual(await answer.evaluate(el => el.getBoundingClientRect().top));
    await page.keyboard.press('Home');
    await expect.poll(() => log.evaluate(node => node.scrollTop)).toBe(0);
    await page.keyboard.press('Shift+' + tab);
    await expect(failed).toBeFocused();
    await page.keyboard.press('Space');
    await expect(log).toHaveCount(0);
    await expect(draft).toHaveText('Keep this draft.');
    expect(watch.pageErrors).toEqual([]);
  });
}
