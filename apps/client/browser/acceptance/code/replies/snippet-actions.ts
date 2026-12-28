import { expect, test, type Page } from '@playwright/test';

export const firstLine = 'const name = "<button>Not a control</button>";';
export const snippet = firstLine + '\n  const locations = "' + 'region/'.repeat(23) + '";';

export async function exerciseWrap(page: Page, touch: boolean): Promise<void> {
  const code = page.getByRole('group', { name: 'Code', exact: true }).first();
  const overflow = () => code.evaluate(el => el.scrollWidth - el.clientWidth);
  await expect.poll(overflow).toBeGreaterThan(0);
  if (!touch) {
    // The final answer replaces the live reply. Wait for its position to settle before focusing it.
    await code.click({ trial: true });
    await code.focus();
    await expect(code).toBeFocused();
    await page.keyboard.press('ArrowRight');
    await expect.poll(() => code.evaluate(el => el.scrollLeft)).toBeGreaterThan(0);
    await page.keyboard.press('ArrowLeft');
    await expect.poll(() => code.evaluate(el => el.scrollLeft)).toBe(0);
  }
  const wrap = page.getByRole('button', { name: 'Wrap lines', exact: true }).first();
  if (touch) await wrap.tap();
  else await wrap.press('Enter');
  await expect(wrap).toHaveAttribute('aria-pressed', 'true');
  await expect.poll(overflow).toBe(0);
  await expect(page.getByRole('button', { name: 'Wrap lines', exact: true }).nth(1)).toHaveAttribute('aria-pressed', 'false');
  expect(await code.textContent()).toBe(snippet);
  expect(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth)).toBe(true);
}

export async function retryCopy(page: Page, touch: boolean): Promise<void> {
  const actions = page.getByRole('group', { name: 'Code block actions' }).first();
  const copy = actions.getByRole('button', { name: 'Copy code' });
  if (touch) {
    const targets = await actions.getByRole('button').evaluateAll(nodes => nodes.map(node => {
      const box = node.getBoundingClientRect();
      return Math.min(box.width, box.height);
    }));
    expect(targets).toHaveLength(2);
    expect(Math.min(...targets)).toBeGreaterThanOrEqual(44);
    await copy.tap();
  } else await copy.press('Enter');
  const status = actions.getByRole('status');
  await expect(status).toHaveText('Could not copy');
  await expect(status).toBeInViewport({ ratio: 1 });
  expect((await status.boundingBox())?.height).toBeGreaterThan(10);
  await page.screenshot({ path: test.info().outputPath('retry.png'), animations: 'disabled' });
  const retry = actions.getByRole('button', { name: 'Could not copy' });
  if (touch) await retry.tap();
  else {
    await expect(retry).toBeFocused();
    await page.keyboard.press('Enter');
  }
  await expect(actions.getByRole('button', { name: 'Copied' })).toHaveAttribute('aria-disabled', 'true');
  await expect(status).toHaveText('Copied');
  expect(await page.evaluate(() => Reflect.get(window, '__snippetCopies'))).toEqual([snippet, snippet]);
  await expect(copy).toBeEnabled();
  await expect(status).toBeEmpty();
}

export async function restoreUnwrapped(page: Page, browserName: string, touch: boolean): Promise<void> {
  const actions = page.getByRole('group', { name: 'Code block actions' });
  const wrap = actions.first().getByRole('button', { name: 'Wrap lines' });
  const code = page.getByRole('group', { name: 'Code', exact: true }).first();
  const tab = browserName === 'webkit' && process.platform === 'darwin' ? 'Alt+Tab' : 'Tab';
  if (touch) await wrap.tap();
  else await wrap.press('Space');
  await expect(wrap).toHaveAttribute('aria-pressed', 'false');
  await expect.poll(() => code.evaluate(el => el.scrollWidth - el.clientWidth)).toBeGreaterThan(0);
  expect(await code.textContent()).toBe(snippet);
  if (touch) await code.focus();
  else {
    await page.keyboard.press(tab);
    await expect(actions.first().getByRole('button', { name: 'Copy code' })).toBeFocused();
    await page.keyboard.press(tab);
  }
  await expect(code).toBeFocused();
  await page.keyboard.press('ArrowRight');
  await expect.poll(() => code.evaluate(el => el.scrollLeft)).toBeGreaterThan(0);
  await page.screenshot({ path: test.info().outputPath('unwrapped.png'), scale: 'css', animations: 'disabled' });
  if (touch) return;
  await page.keyboard.press(tab);
  await expect(actions.nth(1).getByRole('button', { name: 'Wrap lines' })).toBeFocused();
  await page.keyboard.press(tab);
  await expect(actions.nth(1).getByRole('button', { name: 'Copy code' })).toBeFocused();
  await page.keyboard.press('Enter');
  await expect(actions.nth(1).getByRole('status')).toHaveText('Copied');
  await expect(actions.nth(1).getByRole('button', { name: 'Copied' })).toBeFocused();
  await page.screenshot({ path: test.info().outputPath('copied.png'), scale: 'css', animations: 'disabled' });
  expect(await page.evaluate(() => Reflect.get(window, '__snippetCopies'))).toEqual([snippet, snippet, 'plain output']);
}
