import type { Locator } from '@playwright/test';
import { expect, test } from '../../test-hub';
import { installDesktopShell } from '../../gallery/threads/desktop-shell';
import { EVERY_STATE } from '../../gallery/threads/scenario';

test.use({ signedIn: true, hasTouch: true });

async function checkPlaceholder(form: Locator) {
  const prompt = form.locator('.code-editor-placeholder');
  await expect(prompt).toHaveText('Write a message…');
  await expect(prompt).toBeInViewport({ ratio: 1 });
  expect(await prompt.evaluate(node =>
    node.scrollWidth <= node.clientWidth && node.scrollHeight <= node.clientHeight
  ), 'The full Chat prompt fits inside the empty editor').toBe(true);
}

async function checkTouchTargets(form: Locator, width: number) {
  const buttons = form.getByRole('button');
  await expect(buttons).toHaveCount(4);
  const bounds = await buttons.evaluateAll(nodes => nodes.map(node => {
    const { left, right, top, width, height } = node.getBoundingClientRect();
    const clear = [0.1, 0.5, 0.9].every(part => node.contains(document.elementFromPoint(left + width * part, top + height / 2)));
    return { left, right, width, height, clear };
  }));
  for (const [index, box] of bounds.entries()) {
    expect(box.left).toBeGreaterThanOrEqual(bounds[index - 1]?.right ?? 0);
    expect(box.right).toBeLessThanOrEqual(width);
    expect(Math.min(box.width, box.height)).toBeGreaterThanOrEqual(44);
    expect(box.clear).toBe(true);
  }
}

async function checkToolbar(form: Locator, sheet: { x: number; width: number }) {
  const [attach, settings, model, submit] = await form.getByRole('button').evaluateAll(buttons =>
    buttons.map(button => {
      const { left, right, top, height } = button.getBoundingClientRect();
      return { left, right, center: top + height / 2 };
    }));
  if (!attach || !settings || !model || !submit) throw new Error('Missing Chat toolbar control');
  for (const control of [settings, model, submit]) expect(Math.abs(control.center - attach.center)).toBeLessThan(1);
  expect(model.left).toBeGreaterThanOrEqual(settings.right);
  expect(model.left - settings.right).toBeLessThan(submit.left - model.right);
  const inset = sheet.x + sheet.width - submit.right;
  expect(inset).toBeGreaterThanOrEqual(0);
  expect(inset).toBeLessThan(16);
}

async function checkReply(reply: Locator) {
  await expect(reply).toBeInViewport();
  await expect.poll(() => reply.evaluate(node => {
    const box = node.getBoundingClientRect();
    return node.contains(document.elementFromPoint(box.left + box.width / 2, box.top + box.height / 2));
  })).toBe(true);
}

const plainChat = {
  model: 'local-model-with-a-long-display-name',
  prompt: 'Review the latest changes and summarise the risks.',
  reply: 'The review is ready.',
};

for (const [width, height, size] of [[320, 680, 200], [390, 844, 200], [320, 680, 100]] as const) {
  test(`DS-10: send from Chat at ${width}px and ${size}% text without hitting the model picker`, async ({ page, context, watch }, info) => {
    await page.setViewportSize({ width, height });
    await installDesktopShell(context, { ...EVERY_STATE, plainChat });
    const theme = width === 320 ? 'dark' : 'light';
    await page.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
    await page.emulateMedia({ colorScheme: theme, reducedMotion: width === 320 ? 'no-preference' : 'reduce' });
    await page.goto('/code');
    await page.getByRole('button', { name: 'Chat mode', exact: true }).tap();
    const form = page.getByRole('form', { name: 'Chat composer' });
    const picker = form.getByRole('button', { name: 'Model, ' + plainChat.model });
    const send = form.getByRole('button', { name: 'Send', exact: true });
    await expect(picker).toBeVisible();
    await page.evaluate(scale => { document.documentElement.style.fontSize = scale + '%'; }, size);
    await page.evaluate(() => document.fonts.ready);
    await checkPlaceholder(form);
    await form.getByRole('textbox', { name: 'Message' }).fill(plainChat.prompt);
    await expect(form).toHaveCSS('translate', 'none');
    await expect(send).toHaveAttribute('aria-disabled', 'false');
    await page.screenshot({ path: info.outputPath('draft.png'), scale: 'css', animations: 'disabled' });
    await checkTouchTargets(form, width);
    await picker.tap();
    const dialog = page.getByRole('dialog', { name: 'Model', exact: true });
    await expect(dialog).toBeVisible();
    await dialog.getByRole('combobox', { name: 'Search models' }).press('Escape');
    await expect(dialog).toBeHidden();
    await expect(form.getByRole('textbox')).toHaveText(plainChat.prompt);
    await expect(picker).toBeFocused();
    await picker.press('Escape');
    await expect(form.locator('[role="tooltip"]')).toHaveCount(0);
    await form.getByRole('textbox', { name: 'Message' }).evaluate(field => {
      field.addEventListener('focus', () => Reflect.set(window, 'messageFocusedOnTouch', true), { once: true });
    });
    await send.tap();
    const article = page.getByRole('article', { name: 'Reply from ' + plainChat.model });
    await expect(article.getByRole('button', { name: 'Copy reply' })).toBeVisible();
    await expect(form).toHaveCSS('translate', 'none');
    await expect(page.locator('.chat .exchange')).toHaveCSS('translate', 'none');
    await expect(form.locator('h2, [role="tooltip"]')).toHaveCount(0);
    const reply = article.getByText(plainChat.reply, { exact: true });
    await checkReply(reply);
    await page.screenshot({ path: info.outputPath('reply.png'), scale: 'css' });
    expect(await page.evaluate(() => Reflect.get(window, 'messageFocusedOnTouch'))).toBeUndefined();
    await page.keyboard.press('Enter');
    await page.screenshot({ path: info.outputPath('after-enter.png'), animations: 'disabled', scale: 'css' });
    await expect(dialog).toBeHidden();
    await expect(picker).not.toBeFocused();
    const heading = page.getByRole('heading', { name: plainChat.prompt, exact: true });
    await expect(heading).toBeInViewport({ ratio: 1 });
    const titleWidth = await heading.evaluate(title => title.clientWidth / Number.parseFloat(getComputedStyle(title).fontSize));
    expect(titleWidth, 'Leave at least six em for the opening words of the Chat title').toBeGreaterThanOrEqual(6);
    await checkPlaceholder(form);
    if (size === 200) {
      await article.getByText('Reply details').tap();
      await expect(article.getByText(plainChat.model, { exact: true })).toBeVisible();
      await expect(article.getByText(/First text in/)).toBeVisible();
    }
    expect(watch.pageErrors).toEqual([]);
  });
}

for (const width of [390, 1280]) {
  test(`DS-10: Chat keeps the toolbar reachable as a draft grows at ${width}px`, async ({ page, context, watch }, info) => {
    await page.setViewportSize({ width, height: 800 });
    await installDesktopShell(context, { ...EVERY_STATE, plainChat });
    await page.addInitScript(value => localStorage.setItem('anima.theme', value), width === 390 ? 'light' : 'dark');
    await page.goto('/code');
    await page.getByRole('button', { name: 'Chat mode', exact: true }).tap();
    const form = page.getByRole('form', { name: 'Chat composer' });
    const field = form.getByRole('textbox', { name: 'Message' });
    const send = form.getByRole('button', { name: 'Send', exact: true });
    const picker = form.getByRole('button', { name: 'Model, ' + plainChat.model });
    await expect(picker).toBeVisible();
    await expect(picker.locator(width === 390 ? '.compact' : '.name')).toBeVisible();
    await expect(send).toBeDisabled();
    await page.evaluate(() => document.fonts.ready);
    const greeting = form.getByRole('heading', { name: 'What can I help with?' });
    await expect(greeting).toBeInViewport({ ratio: 1 });
    await expect(greeting.locator('svg[aria-hidden="true"]')).toBeVisible();
    const heading = await greeting.boundingBox();
    const sheet = await form.locator('.card').boundingBox();
    if (!heading || !sheet) throw new Error('Chat greeting or composer is missing');
    expect(Math.abs(heading.x - sheet.x)).toBeLessThan(1);
    expect(heading.y + heading.height).toBeLessThanOrEqual(sheet.y + 1);
    const plane = await greeting.locator('svg').boundingBox();
    if (!plane) throw new Error('Missing greeting illustration');
    expect(Math.abs(plane.x + plane.width / 2 - sheet.x - sheet.width / 2)).toBeLessThan(1);
    await checkPlaceholder(form);
    await checkToolbar(form, sheet);
    await page.screenshot({ path: info.outputPath('welcome.png'), animations: 'disabled', scale: 'css' });
    await field.fill('Help me plan the next release. Include a short summary for the team and flag any changes that need a closer look.');
    await expect(send).toBeEnabled();
    await page.screenshot({ path: info.outputPath('writing.png'), animations: 'disabled', scale: 'css' });
    await field.fill(plainChat.prompt.repeat(60));
    await expect(field).toBeFocused();
    await expect.poll(() => field.evaluate(node => node.scrollHeight > node.clientHeight)).toBe(true);
    await page.keyboard.type(' End.');
    await expect(field).toHaveText(plainChat.prompt.repeat(60) + ' End.');
    await checkToolbar(form, sheet);
    await page.screenshot({ path: info.outputPath('long.png'), animations: 'disabled', scale: 'css' });
    await expect.poll(() => field.evaluate(node => {
      const selection = window.getSelection();
      if (!selection?.isCollapsed || !node.contains(selection.focusNode)) return false;
      const caret = selection.getRangeAt(0).getBoundingClientRect();
      const box = node.getBoundingClientRect();
      return caret.height > 0 && caret.top >= box.top - 1 && caret.bottom <= box.bottom + 1;
    })).toBe(true);
    const controls = form.getByRole('button');
    await expect(controls).toHaveCount(4);
    for (const button of await controls.all()) await expect(button).toBeInViewport({ ratio: 1 });
    await expect.poll(() => form.evaluate(node => node.scrollWidth <= node.clientWidth)).toBe(true);
    await field.fill(plainChat.prompt);
    await send.tap();
    await expect(page.getByRole('article', { name: 'Reply from ' + plainChat.model })).toContainText(plainChat.reply);
    await expect(field).toBeFocused();
    await expect(field).toHaveAttribute('contenteditable', 'true');
    await page.keyboard.type('Next question');
    await expect(field).toHaveText('Next question');
    await expect(form).toHaveCSS('translate', 'none');
    await page.screenshot({ path: info.outputPath('followup.png'), animations: 'disabled', scale: 'css' });
    expect(watch.pageErrors).toEqual([]);
  });
}
