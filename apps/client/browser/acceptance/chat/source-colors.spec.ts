import { expect, test } from '../../test-hub';
import { installDesktopShell } from '../../gallery/threads/desktop-shell';
import { EVERY_STATE } from '../../gallery/threads/scenario';

test.use({ signedIn: true, reducedMotion: 'reduce' });

const snippet = [
  'export function greeting(name: string) {',
  '  const hello = "Welcome";',
  '  return hello + ", " + name;',
  '}',
].join('\n');
const patch = [
  '--- a/hello.ts', '+++ b/hello.ts', '@@ -1,3 +1,3 @@',
  ' function hello() {', '-  return "Hi";', '+  return "Welcome";', ' }',
].join('\n');
const literal = '<button>Not a control</button>';

for (const [width, theme] of [[1280, 'dark'], [390, 'light'], [320, 'dark']] as const) {
  test('Chat shows source tokens and signed changes at ' + String(width) + 'px', async ({ context, page, watch }, info) => {
    const prompt = 'Show the code and the change.';
    const reply = ['~~~ts', snippet, '~~~', '~~~diff', patch, '~~~', '~~~unknown', literal, '~~~'].join('\n');
    await page.setViewportSize({ width, height: 850 });
    await installDesktopShell(context, { ...EVERY_STATE, plainChat: { model: 'local-model', prompt, reply } });
    await page.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
    await page.goto('/code');
    await page.getByRole('button', { name: 'Chat mode', exact: true }).click();
    const editor = page.getByRole('textbox', { name: 'Message' });
    await editor.fill(prompt);
    await editor.press('Enter');
    const blocks = page.getByRole('article').locator('pre code');
    await expect(blocks).toHaveCount(3);
    await expect(blocks.first().locator('.syntax')).toBeVisible();
    expect(await blocks.allTextContents()).toEqual([snippet, patch, literal]);
    await expect(page.getByRole('button', { name: 'Not a control' })).toHaveCount(0);
    await expect(page.getByText('ts', { exact: true })).toBeVisible();
    const colors = await blocks.first().locator('.syntax span').evaluateAll(spans =>
      new Set(spans.map(span => getComputedStyle(span).color)).size);
    expect(colors).toBeGreaterThanOrEqual(3);
    const diff = blocks.nth(1);
    await expect(diff.locator('.added')).toHaveText('+  return "Welcome";');
    await expect(diff.locator('.removed')).toHaveText('-  return "Hi";');
    await expect(diff.locator('.file')).toHaveCount(2);
    for (const [name, main, other] of [['added', 1, 0], ['removed', 0, 1]] as const) {
      const rgb = await diff.locator('.' + name).evaluate(line => getComputedStyle(line).color.match(/\d+/gu)?.map(Number));
      expect(rgb?.[main]).toBeGreaterThan(rgb?.[other] ?? 255);
    }
    await expect(page.getByRole('button', { name: 'Copy code', exact: true })).toHaveCount(3);
    await page.evaluate(() => document.fonts.ready);
    await blocks.first().scrollIntoViewIfNeeded();
    expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBeLessThanOrEqual(width);
    await page.screenshot({ path: info.outputPath('source.png'), scale: 'css', animations: 'disabled' });
    expect(watch.pageErrors).toEqual([]);
  });
}

for (const [width, theme] of [[1280, 'dark'], [390, 'light']] as const) {
  test('Chat recognizes unified changes without a language hint at ' + String(width), async ({ context, page, watch }, info) => {
    const prompt = 'Give returning members a warmer welcome.';
    const revised = [
      'export function greet(name: string) {',
      '  const first = name.split(" ")[0];',
      '  return `Welcome back, ${first}!`;',
      '}',
    ].join('\n');
    const change = [
      '--- a/greet.ts', '+++ b/greet.ts', '@@ -1,3 +1,4 @@',
      ' export function greet(name: string) {',
      '-  return "Hello, " + name;',
      '+  const first = name.split(" ")[0];',
      '+  return `Welcome back, ${first}!`;', ' }',
    ].join('\n');
    const reply = ['Use their first name to keep the greeting personal.', '', '~~~typescript', revised, '~~~',
      '', 'Here’s what changed in `greet.ts`.', '', '~~~', change, '~~~'].join('\n');
    await page.setViewportSize({ width, height: 900 });
    await installDesktopShell(context, { ...EVERY_STATE, plainChat: { model: 'Qwen Coder', prompt, reply } });
    await page.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
    await page.goto('/code');
    await page.getByRole('button', { name: 'Chat mode', exact: true }).click();
    const editor = page.getByRole('textbox', { name: 'Message' });
    await editor.fill(prompt);
    await editor.press('Enter');
    const blocks = page.getByRole('article').locator('pre code');
    await expect(blocks.first().locator('.syntax')).toBeVisible();
    await expect(page.getByText('diff', { exact: true })).toBeVisible();
    await expect(blocks.last().locator('.added')).toHaveCount(2);
    await expect(blocks.last().locator('.removed')).toHaveCount(1);
    expect(await blocks.allTextContents()).toEqual([revised, change]);
    await page.evaluate(() => document.fonts.ready);
    await page.screenshot({ path: info.outputPath('greeting.png'), scale: 'css', animations: 'disabled' });
    expect(watch.pageErrors).toEqual([]);
  });
}

test('Chat keeps filenames neutral between unified patches without git separators', async ({ context, page, watch }, info) => {
  const prompt = 'Show changes to both greeting files.';
  const change = [
    '--- a/greet.ts', '+++ b/greet.ts', '@@ -1 +1 @@',
    '-const title = "Hi";', '+const title = "Welcome";',
    '--- a/message.txt', '+++ b/message.txt', '@@ -1,2 +1,2 @@',
    ' Greeting', '--- old text', '+++ new text',
  ].join('\n');
  const reply = ['~~~', change, '~~~'].join('\n');
  await installDesktopShell(context, { ...EVERY_STATE, plainChat: { model: 'local-model', prompt, reply } });
  await page.goto('/code');
  await page.getByRole('button', { name: 'Chat mode', exact: true }).click();
  const editor = page.getByRole('textbox', { name: 'Message' });
  await editor.fill(prompt);
  await editor.press('Enter');
  await expect(page.getByRole('button', { name: 'Copy code', exact: true })).toBeVisible();
  const diff = page.getByRole('article').locator('pre code');
  await expect(diff).toBeInViewport({ ratio: 1 });
  await page.evaluate(() => document.fonts.ready);
  await page.screenshot({ path: info.outputPath('multi-file.png'), scale: 'css', animations: 'disabled' });
  expect(await diff.textContent()).toBe(change);
  expect(await diff.locator('.file').allTextContents()).toEqual(['--- a/greet.ts', '+++ b/greet.ts', '--- a/message.txt', '+++ b/message.txt']);
  expect(await diff.locator('.hunk').allTextContents()).toEqual(['@@ -1 +1 @@', '@@ -1,2 +1,2 @@']);
  expect(await diff.locator('.removed').allTextContents()).toEqual(['-const title = "Hi";', '--- old text']);
  expect(await diff.locator('.added').allTextContents()).toEqual(['+const title = "Welcome";', '+++ new text']);
  expect(watch.pageErrors).toEqual([]);
});
