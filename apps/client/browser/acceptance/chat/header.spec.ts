import { expect, test, type Locator, type Page } from '@playwright/test';
import { installDesktopShell } from '../../gallery/threads/desktop-shell';
import { EVERY_STATE } from '../../gallery/threads/scenario';
import { HUB_ORIGIN } from '../../synthetic/access';
import { installSyntheticHub } from '../../synthetic/synthetic-hub';

const draft = 'Review the maintenance plan for the primary reporting server';
const plainChat = { model: 'local-model', cloud: ['@claude/opus'], prompt: draft, reply: 'Unused' };
const failure = 'Could not save chat details. Check local storage and reload.';

/** Fail just the next metadata write, leaving the saved conversation and draft intact. */
function failPin(): void {
  const setItem = Storage.prototype.setItem;
  Storage.prototype.setItem = function (key, value) {
    if (this === localStorage && key.endsWith(':details') && value.includes('"pinned":true')) {
      Storage.prototype.setItem = setItem;
      throw new DOMException('Synthetic storage full', 'QuotaExceededError');
    }
    setItem.call(this, key, value);
  };
}

async function activate(button: Locator, touch: boolean): Promise<void> {
  if (touch) await button.tap();
  else await button.press('Enter');
}

async function touchBounds(trigger: Locator) {
  // A press scales the button to 97%. Measure its target at rest, before and after the tap.
  await expect(trigger).toHaveCSS('scale', /^(?:none|1(?: 1)?)$/);
  const box = await trigger.boundingBox();
  expect(Math.min(box?.width ?? 0, box?.height ?? 0)).toBeGreaterThanOrEqual(44);
  return box;
}

async function options(page: Page, touch: boolean): Promise<Locator> {
  const trigger = page.getByRole('button', { name: 'Chat options', exact: true });
  await expect(trigger).toBeInViewport({ ratio: 1 });
  if (touch) await touchBounds(trigger);
  await activate(trigger, touch);
  const menu = page.getByRole('menu', { name: 'Chat options' });
  await expect(trigger).toHaveAttribute('aria-expanded', 'true');
  await expect(menu).toBeInViewport({ ratio: 1 });
  await expect(menu.getByRole('menuitem', { name: 'Refresh models' })).toBeFocused();
  if (touch) {
    const box = await touchBounds(trigger);
    await expect.poll(async () => {
      const panel = await menu.boundingBox();
      return panel && box ? Math.abs(panel.x + panel.width - box.x - box.width) : Infinity;
    }).toBeLessThanOrEqual(1);
    const items = await menu.getByRole('menuitem').evaluateAll(nodes => nodes.map(el => el instanceof HTMLElement ? el.offsetHeight : 0));
    expect(Math.min(...items)).toBeGreaterThanOrEqual(44);
  }
  return menu;
}

async function pin(page: Page, touch: boolean): Promise<void> {
  const menu = await options(page, touch);
  const item = menu.getByRole('menuitem', { name: 'Pin', exact: true });
  if (touch) await item.tap();
  else {
    for (let i = 0; i < 3; i++) await page.keyboard.press('ArrowDown');
    await expect(item).toBeFocused();
    await page.keyboard.press('Enter');
  }
  await expect(menu).toBeHidden();
}

async function selectCloud(page: Page, touch: boolean): Promise<void> {
  const cloud = page.getByText('Cloud · Anthropic', { exact: true });
  await expect(cloud).toHaveCount(0);
  await activate(page.getByRole('button', { name: 'Model, local-model' }), touch);
  const picker = page.getByRole('dialog', { name: 'Model' });
  if (touch) await picker.getByRole('option', { name: /Claude Opus/ }).tap();
  else {
    const search = picker.getByRole('combobox', { name: 'Search models' });
    await search.fill('opus');
    await expect(picker.getByRole('option', { name: /Claude Opus/ })).toBeVisible();
    await search.press('Enter');
  }
  await expect(picker).toBeHidden();
  await expect(cloud).toBeInViewport({ ratio: 1 });
}

async function checkCloudTitle(page: Page, touch: boolean): Promise<void> {
  await selectCloud(page, touch);
  const cloud = page.getByText('Cloud · Anthropic', { exact: true });
  const heading = page.getByRole('heading', { level: 1, name: draft });
  await expect(heading).toHaveAttribute('title', draft);
  await expect(heading).toBeInViewport({ ratio: 1 });
  const title = await heading.boundingBox();
  const label = await cloud.boundingBox();
  const trigger = await page.getByRole('button', { name: 'Chat options', exact: true }).boundingBox();
  if (!title || !label || !trigger) throw new Error('Missing Chat header');
  // Keep at least the first word legible before the ellipsis.
  const firstWord = await heading.evaluate(node => {
    const range = document.createRange();
    range.selectNodeContents(node);
    if (node.firstChild) range.setEnd(node.firstChild, 6);
    return range.getBoundingClientRect().width;
  });
  expect(title.width).toBeGreaterThan(firstWord);
  expect(title.x + title.width).toBeLessThanOrEqual(label.x);
  expect(label.x + label.width).toBeLessThanOrEqual(trigger.x);
}

async function checkEnlargedHeader(page: Page): Promise<void> {
  const title = page.getByRole('heading', { level: 1, name: draft });
  const cloud = page.getByText('Cloud · Anthropic', { exact: true });
  const options = page.getByRole('button', { name: 'Chat options', exact: true });
  await expect(title).toBeInViewport({ ratio: 1 });
  await expect(cloud).toBeInViewport({ ratio: 1 });
  await expect(options).toBeInViewport({ ratio: 1 });
  const room = await title.evaluate(node => node.clientWidth / Number.parseFloat(getComputedStyle(node).fontSize));
  expect(room).toBeGreaterThanOrEqual(6);
  const top = await cloud.evaluate(node => node.getBoundingClientRect().top);
  for (const control of [title, options]) {
    expect(await control.evaluate(node => node.getBoundingClientRect().bottom)).toBeLessThanOrEqual(top);
  }
  await options.tap();
  await expect(page.getByRole('menuitem', { name: 'Pin', exact: true })).toBeInViewport();
}

for (const viewport of [{ width: 1280, height: 800 }, { width: 390, height: 844 }, { width: 320, height: 680 }]) {
  const touch = viewport.width < 640;
  test.describe(`DS-10: Chat options at ${String(viewport.width)}px`, () => {
    test.use({ viewport, hasTouch: touch });
    if (touch) {
      test('keep the cloud provider and title readable at double text size', async ({ page, context }, info) => {
        await installDesktopShell(context, { ...EVERY_STATE, plainChat });
        await (await installSyntheticHub(context)).signIn();
        await page.emulateMedia({ reducedMotion: 'reduce' });
        await page.goto(`${HUB_ORIGIN}/code`);
        await activate(page.getByRole('button', { name: 'Chat mode', exact: true }), touch);
        await page.getByRole('textbox', { name: 'Message' }).fill(draft);
        await selectCloud(page, touch);
        await page.evaluate(() => { document.documentElement.style.fontSize = '200%'; });
        await page.evaluate(() => document.fonts.ready);
        await page.screenshot({ path: info.outputPath('provider.png'), animations: 'disabled' });
        await checkEnlargedHeader(page);
        if (viewport.width === 320) {
          await editDraftEnd(page, info.project.name);
          await page.screenshot({ path: info.outputPath('edited-draft.png'), animations: 'disabled' });
        }
      });
    }

    for (const theme of ['dark', 'light']) {
      test(`recover from a failed pin without losing the draft in ${theme}`, async ({ page, context }, info) => {
        await installDesktopShell(context, { ...EVERY_STATE, plainChat });
        await (await installSyntheticHub(context)).signIn();
        await page.addInitScript(choice => localStorage.setItem('anima.theme', choice), theme);
        await page.emulateMedia({ reducedMotion: theme === 'light' ? 'reduce' : 'no-preference' });
        await page.goto(`${HUB_ORIGIN}/code`);
        await activate(page.getByRole('button', { name: 'Chat mode', exact: true }), touch);
        const message = page.getByRole('textbox', { name: 'Message' });
        const sidebar = page.getByRole('complementary', { name: 'Conversations' });
        const trigger = page.getByRole('button', { name: 'Chat options', exact: true });
        await expect(sidebar).toHaveCount(touch ? 0 : 1);
        await message.fill(draft);
        await checkCloudTitle(page, touch);
        const menu = await options(page, touch);
        await expect(menu.getByRole('menuitem', { name: 'Pin', exact: true })).toBeVisible();
        await page.screenshot({ path: info.outputPath('options.png'), animations: 'disabled' });
        await page.keyboard.press('Escape');
        await expect(menu).toBeHidden();
        await expect(trigger).toHaveAttribute('aria-expanded', 'false');
        await expect(trigger).toBeFocused();

        await page.evaluate(failPin);
        await pin(page, touch);
        const alert = page.getByRole('alert').filter({ hasText: failure });
        await expect(alert).toBeInViewport({ ratio: 1 });
        await expect(message).toHaveText(draft);
        await page.screenshot({ path: info.outputPath('failed.png'), animations: 'disabled' });
        await pin(page, touch);
        await expect(alert).toHaveCount(0);
        await page.reload();
        await expect(message).toHaveText(draft);
        await options(page, touch);
        await expect(menu.getByRole('menuitem', { name: 'Unpin', exact: true })).toBeVisible();
        await page.keyboard.press('Escape');
        if (touch) await page.getByRole('button', { name: 'Toggle the chat list' }).tap();
        await expect(sidebar.getByRole('heading', { name: 'Pinned' })).toBeVisible();
        await expect(sidebar.getByRole('button', { name: 'Open chat ' + draft })).toHaveAttribute('aria-current', 'true');
      });
    }
  });
}

async function editDraftEnd(page: Page, engine: string) {
  const mac = process.platform === 'darwin';
  const tab = mac && engine === 'webkit' ? 'Alt+Tab' : 'Tab';
  const message = page.getByRole('textbox', { name: 'Message' });
  await page.keyboard.press('Escape');
  await expect(page.getByRole('button', { name: 'Chat options', exact: true })).toBeFocused();
  await page.keyboard.press(tab);
  await expect(message).toBeFocused();
  await page.keyboard.press(mac ? 'Meta+ArrowUp' : 'Control+Home');
  await page.keyboard.press(mac ? 'Meta+ArrowDown' : 'Control+End');
  const visibleEnd = () => message.evaluate(node => {
    const range = document.createRange();
    range.selectNodeContents(node);
    const end = Array.from(range.getClientRects()).filter(rect => rect.width > 0).at(-1);
    const box = node.getBoundingClientRect();
    return end && end.top >= box.top - 1 && end.bottom <= box.bottom + 1 &&
      [end.left + 1, end.right - 1].every(x => node.contains(document.elementFromPoint(x, end.top + end.height / 2)));
  });
  await expect.poll(visibleEnd).toBe(true);
  await page.keyboard.insertText('.');
  await expect(message).toHaveText(draft + '.');
  await page.keyboard.press(tab);
  await expect(page.getByRole('button', { name: 'Attach files' })).toBeFocused();
  await page.keyboard.press('Shift+' + tab);
  await expect(message).toBeFocused();
  await expect(page.getByRole('tooltip')).toHaveCount(0);
  await expect.poll(visibleEnd).toBe(true);
  await expect(page.getByRole('button', { name: 'Send', exact: true })).toBeInViewport({ ratio: 1 });
  await expect(page.getByRole('article')).toHaveCount(0);
}
