import type { Locator } from '@playwright/test';
import { expect, test } from '../../test-hub';
import { installDesktopShell } from '../../gallery/threads/desktop-shell';
import { EVERY_STATE } from '../../gallery/threads/scenario';

test.use({ signedIn: true, reducedMotion: 'reduce', viewport: { width: 320, height: 844 } });

const source = 'src/runtime/devices/processor/architecture.ts';
const plainChat = {
  model: 'local-model',
  prompt: 'Compare the last two builds.',
  reply: [
    'Tests for `' + source + '`',
    '',
    '| Build | OS | Time | Passed | Report |',
    '| --- | --- | --- | --- | --- |',
    '| Today | Mac | 4m | 20 | [New](https://example.org/new) |',
    '',
    '| Build | OS | Time | Passed | Report |',
    '| --- | --- | --- | --- | --- |',
    '| Prior | Mac | 5m | 18 | [Old](https://example.org/old) |',
  ].join('\n'),
};

function offset(table: Locator) {
  return table.evaluate(el => el.scrollLeft);
}

async function reachable(link: Locator) {
  await expect(link).toBeFocused();
  await expect(link).toBeInViewport({ ratio: 1 });
  await expect.poll(() => link.evaluate(el => {
    const box = el.getBoundingClientRect();
    return el.contains(document.elementFromPoint(box.left + box.width / 2, box.top + box.height / 2));
  })).toBe(true);
}

for (const theme of ['dark', 'light']) {
  test('Chat keeps keyboard panning local to each Markdown table in ' + theme, async ({ context, page, watch, browserName }, info) => {
    const tab = browserName === 'webkit' && process.platform === 'darwin' ? 'Alt+Tab' : 'Tab';
    await installDesktopShell(context, { ...EVERY_STATE, plainChat });
    await page.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
    await page.goto('/code');
    await page.getByRole('button', { name: 'Chat mode', exact: true }).press('Enter');
    const editor = page.getByRole('textbox', { name: 'Message' });
    await editor.fill(plainChat.prompt);
    await editor.press('Enter');
    const answer = page.getByRole('article', { name: 'Reply from local-model' });
    await expect(answer.getByRole('button', { name: 'Copy reply' })).toBeVisible();
    await editor.fill('Which tests failed?');
    await page.evaluate(() => { document.documentElement.style.fontSize = '200%'; });
    await page.evaluate(() => document.fonts.ready);
    const inline = answer.locator('code');
    await expect(inline).toHaveText(source);
    await inline.evaluate(el => el.closest('p')?.scrollIntoView({ block: 'center', behavior: 'instant' }));
    await page.screenshot({ path: info.outputPath('source.png'), scale: 'css' });
    await expect(inline).toBeInViewport({ ratio: 1 });
    expect(await inline.evaluate(el => el.getClientRects().length)).toBeGreaterThan(1);
    const tables = answer.getByRole('group', { name: 'Scrollable table' });
    await expect(tables).toHaveCount(2);
    const first = tables.first();
    const second = tables.last();
    const latest = first.getByRole('link', { name: 'New' });
    const previous = second.getByRole('link', { name: 'Old' });
    await first.press('ArrowRight');
    await expect.poll(() => offset(first)).toBeGreaterThan(0);
    expect(await offset(second)).toBe(0);
    await page.keyboard.press(tab);
    await reachable(latest);
    const position = await offset(first);
    await page.keyboard.press(tab);
    await expect(second).toBeFocused();
    await page.keyboard.press('ArrowRight');
    await expect.poll(() => offset(second)).toBeGreaterThan(0);
    await page.screenshot({ path: info.outputPath('second.png'), scale: 'css' });
    await page.keyboard.press(tab);
    await reachable(previous);
    await page.screenshot({ path: info.outputPath('report.png'), scale: 'css' });
    expect(await offset(first)).toBe(position);
    await page.keyboard.press('Shift+' + tab);
    await expect(second).toBeFocused();
    await page.keyboard.press('Shift+' + tab);
    await reachable(latest);
    await expect(editor).toHaveText('Which tests failed?');
    expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBeLessThanOrEqual(320);
    expect(watch.pageErrors).toEqual([]);
  });
}
