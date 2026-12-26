import type { Locator, Page } from '@playwright/test';
import { expect, test } from '../../../test-hub';
import { installDesktopShell } from '../../../gallery/threads/desktop-shell';
import { EVERY_STATE } from '../../../gallery/threads/scenario';
import { installCodeAnswers } from '../../../gallery/code-phone/answers';
import { HUB_ORIGIN } from '../../../synthetic/access';

test.use({
  hasTouch: true, signedIn: true, reducedMotion: 'reduce',
  userAgent: 'Mozilla/5.0 (iPhone; CPU iPhone OS 18_0 like Mac OS X) AppleWebKit/605.1.15 Mobile/15E148',
});

interface Submission {
  thread: string;
  command: string;
  prompt: string;
}

async function followUps(page: Page, loseResponse = false) {
  const sent: Submission[] = [];
  const checked: string[] = [];
  const state = { sent, checked, recorded: false };
  await page.route(HUB_ORIGIN + '/graphql', async route => {
    const { query, variables } = route.request().postDataJSON() as {
      query: string; variables: { input: Submission; command: string };
    };
    if (query.includes('MobileRemotePrompt')) {
      sent.push(variables.input);
      if (loseResponse && sent.length === 1) {
        return route.fulfill({ json: { errors: [{ message: 'Missing receipt', extensions: { code: 'INTERNAL' } }] } });
      }
      const receipt = { command: variables.input.command, state: sent.length === 1 ? 'refused' : 'delivered', cause: null };
      return route.fulfill({ json: { data: { sendAgentThreadPrompt: receipt } } });
    }
    if (!query.includes('MobileRemoteCommand')) return route.fallback();
    checked.push(variables.command);
    if (loseResponse && sent.length === 1) {
      return route.fulfill({ json: { errors: [{ message: 'Missing receipt', extensions: { code: 'INTERNAL' } }] } });
    }
    const receipt = { command: variables.command, state: state.recorded ? 'recorded' : 'delivered', cause: null };
    await route.fulfill({ json: { data: { agentThreadCommand: receipt } } });
  });
  return state;
}

async function touchTarget(button: Locator) {
  await button.scrollIntoViewIfNeeded();
  await expect(button).toBeInViewport({ ratio: 0.99 });
  const fits = await button.evaluate(el => {
    const { width, height } = el.getBoundingClientRect();
    return { width, height, clipped: el.scrollWidth > el.clientWidth + 1 };
  });
  expect(fits.clipped).toBe(false);
  expect(fits.width).toBeGreaterThanOrEqual(44);
  expect(fits.height).toBeGreaterThanOrEqual(44);
}

async function checkToolbar(actions: Locator, width: number) {
  const tools = ['Add attachment', 'Continue', 'Run tests', 'Explain', 'Send follow-up'];
  let previous = 0;
  for (const name of tools) {
    const tool = actions.getByRole('button', { name, exact: true });
    await touchTarget(tool);
    const rect = await tool.evaluate(el => el.getBoundingClientRect().toJSON());
    expect(rect.left).toBeGreaterThanOrEqual(previous);
    expect(rect.right).toBeLessThanOrEqual(width);
    previous = rect.right;
  }
}

for (const width of [320, 390]) {
  test('DS-14: retain a refused follow-up until the corrected message is confirmed at ' + String(width) + 'px', async ({ page, context, watch }, info) => {
    await page.setViewportSize({ width, height: width === 320 ? 568 : 844 });
    await installDesktopShell(context, EVERY_STATE);
    await installCodeAnswers(context);
    await page.addInitScript(theme => localStorage.setItem('anima.theme', theme), width === 320 ? 'dark' : 'light');
    const state = await followUps(page);
    await page.goto('/code?thread=attention');
    const actions = page.getByRole('region', { name: 'Thread actions' });
    const input = actions.getByRole('textbox', { name: 'Follow-up' });
    const send = actions.getByRole('button', { name: 'Send follow-up' });
    const status = actions.getByRole('status');
    await expect(send).toBeDisabled();
    await checkToolbar(actions, width);
    await page.screenshot({ path: info.outputPath('composer.png'), animations: 'disabled', scale: 'css' });
    await actions.getByRole('button', { name: 'Run tests' }).tap();
    await expect(input).toHaveValue('Run tests');
    await touchTarget(send);
    await send.tap();
    await expect(status).toContainText('refused the action');
    await expect(input).toHaveValue('Run tests');
    await expect(input).toBeEditable();
    await page.screenshot({ path: info.outputPath('refused.png'), animations: 'disabled', scale: 'css' });

    const corrected = 'Run checkout tests only';
    await input.fill(corrected);
    await send.tap();
    await expect(status).toContainText('Waiting for its result');
    await expect(input).toHaveValue(corrected);
    await expect(input).toBeDisabled();
    await expect(send).toBeDisabled();
    const check = actions.getByRole('button', { name: 'Check follow-up status' });
    await page.screenshot({ path: info.outputPath('pending.png'), animations: 'disabled', scale: 'css' });
    await touchTarget(check);
    const before = state.checked.length;
    await check.tap();
    await expect.poll(() => state.checked.length).toBeGreaterThan(before);
    await expect(check).toBeEnabled();
    state.recorded = true;
    await page.evaluate(() => window.dispatchEvent(new Event('online')));
    await expect(status).toContainText('confirmed the action');
    await expect(check).toHaveCount(0);
    await expect(input).toBeEditable();
    await expect(input).toHaveValue('');
    await expect(send).toBeDisabled();
    await page.screenshot({ path: info.outputPath('confirmed.png'), animations: 'disabled', scale: 'css' });
    expect(state.sent).toMatchObject([
      { thread: 'attention', prompt: 'Run tests' },
      { thread: 'attention', prompt: corrected },
    ]);
    expect(new Set(state.sent.map(row => row.command)).size).toBe(2);
    expect([...new Set(state.checked)]).toEqual([state.sent[1]?.command]);
    expect(watch.pageErrors).toEqual([]);
  });
}

test('DS-14: retry a missing phone receipt using the original follow-up ID', async ({ page, context, watch }, info) => {
  await page.setViewportSize({ width: 320, height: 700 });
  await installDesktopShell(context, EVERY_STATE);
  await installCodeAnswers(context);
  const state = await followUps(page, true);
  await page.goto('/code?thread=attention');
  const actions = page.getByRole('region', { name: 'Thread actions' });
  const input = actions.getByRole('textbox', { name: 'Follow-up' });
  const message = 'Check the payment flow';
  await input.fill(message);
  await actions.getByRole('button', { name: 'Send follow-up' }).tap();
  await expect(input).toHaveValue(message);
  await expect(input).toBeDisabled();
  const retry = actions.getByRole('button', { name: 'Retry same follow-up' });
  await touchTarget(retry);
  await page.screenshot({ path: info.outputPath('retry.png'), animations: 'disabled', scale: 'css' });
  await retry.tap();
  await expect(actions.getByRole('status')).toHaveText(['Follow-up · Sent to the computer. Waiting for its result.']);
  await expect(retry).toHaveCount(0);
  expect(state.sent).toHaveLength(2);
  expect(state.sent[0]).toMatchObject({ thread: 'attention', prompt: message, command: expect.any(String) });
  expect(state.sent[1]).toEqual(state.sent[0]);
  expect(watch.pageErrors).toEqual([]);
});

for (const width of [320, 390]) {
  test('DS-14: keep the phone follow-up readable and reach the last suggestion at ' + String(width) + 'px', async ({ page, context, watch }, info) => {
    await page.setViewportSize({ width, height: width === 320 ? 700 : 844 });
    await installDesktopShell(context, EVERY_STATE);
    await installCodeAnswers(context);
    await page.addInitScript(theme => localStorage.setItem('anima.theme', theme), width === 320 ? 'dark' : 'light');
    await page.goto('/code?thread=attention');
    const actions = page.getByRole('region', { name: 'Thread actions' });
    const input = actions.getByRole('textbox', { name: 'Follow-up' });
    const attach = actions.getByRole('button', { name: 'Add attachment' });
    const send = actions.getByRole('button', { name: 'Send follow-up' });
    await expect(input).toBeEditable();
    await page.evaluate(async size => {
      document.documentElement.style.fontSize = size;
      await document.fonts.ready;
    }, width === 320 ? '200%' : '100%');
    await page.screenshot({ path: info.outputPath('message.png'), animations: 'disabled' });
    const field = await input.evaluate(el => {
      const style = getComputedStyle(el);
      const room = el.clientHeight - parseFloat(style.paddingTop) - parseFloat(style.paddingBottom);
      return { lines: room / parseFloat(style.lineHeight), width: el.clientWidth };
    });
    expect(field.lines).toBeLessThan(1.5);
    expect(field.width).toBeGreaterThan(width * 0.6);
    await expect(input).toBeInViewport({ ratio: 0.99 });
    for (const button of [attach, send]) {
      await expect(button).toBeInViewport({ ratio: 0.99 });
      await touchTarget(button);
      expect(await button.evaluate(el => el.getBoundingClientRect().top)).toBeGreaterThanOrEqual(
        await input.evaluate(el => el.getBoundingClientRect().bottom),
      );
    }
    if (width === 390) await expect(actions.getByText('Run tests', { exact: true })).toBeVisible();
    const explain = actions.getByRole('button', { name: 'Explain', exact: true });
    await touchTarget(explain);
    await explain.tap();
    await expect(input).toHaveValue('Explain changes');
    await expect(send).toBeEnabled();
    await attach.tap();
    for (const name of ['Photos', 'Camera', 'Files']) await touchTarget(actions.getByRole('button', { name, exact: true }));
    await attach.tap();
    await expect(input).toHaveValue('Explain changes');
    await expect(send).toBeEnabled();
    await expect(attach).toHaveAttribute('aria-expanded', 'false');
    await expect(input).toBeInViewport({ ratio: 0.99 });
    await expect(send).toBeInViewport({ ratio: 0.99 });
    const bar = page.getByRole('navigation', { name: 'Main' });
    expect(await send.evaluate(el => el.getBoundingClientRect().bottom)).toBeLessThanOrEqual(
      await bar.evaluate(el => el.getBoundingClientRect().top),
    );
    // Closing the choices must leave conversation text above the draft.
    await expect(page.locator('.conversation-history')).toBeInViewport({ ratio: 0.99 });
    await page.screenshot({ path: info.outputPath('suggested.png'), animations: 'disabled' });
    expect(watch.pageErrors).toEqual([]);
  });
}

test('DS-14: all phone suggestions fit before a swipe and lead to the draft by keyboard', async ({ page, context, watch }, info) => {
  await page.setViewportSize({ width: 320, height: 700 });
  await installDesktopShell(context, EVERY_STATE);
  await installCodeAnswers(context);
  await page.goto('/code?thread=attention');
  const actions = page.getByRole('region', { name: 'Thread actions' });
  const input = actions.getByRole('textbox', { name: 'Follow-up' });
  await expect(input).toBeEditable();
  await page.evaluate(async () => {
    document.documentElement.style.fontSize = '200%';
    await document.fonts.ready;
  });
  const suggestion = (name: string) => actions.getByRole('button', { name, exact: true });
  const buttons = [suggestion('Continue'), suggestion('Run tests'), suggestion('Explain')] as const;
  await page.screenshot({ path: info.outputPath('shortcuts.png'), animations: 'disabled', scale: 'css' });
  const row = actions.locator('.suggestions');
  expect(await row.evaluate(node => node.scrollWidth - node.clientWidth)).toBeLessThanOrEqual(1);
  expect(await row.evaluate(node => node.getBoundingClientRect().height)).toBeLessThanOrEqual(64);
  for (const button of buttons) {
    await expect(button.locator('svg')).toBeVisible();
    await expect(button).toBeInViewport({ ratio: 0.99 });
    await touchTarget(button);
  }
  await buttons[0].focus();
  await page.keyboard.press('Tab');
  await expect(buttons[1]).toBeFocused();
  await page.keyboard.press('Tab');
  await expect(buttons[2]).toBeFocused();
  await page.keyboard.press('Enter');
  await expect(input).toHaveValue('Explain changes');
  await expect(input).toBeFocused();
  expect(watch.pageErrors).toEqual([]);
});

test('DS-14: session and draft controls reflow without collisions at double text size', async ({ page, context, watch }, info) => {
  await page.setViewportSize({ width: 420, height: 880 });
  await installDesktopShell(context, EVERY_STATE);
  await installCodeAnswers(context);
  await page.route(HUB_ORIGIN + '/graphql', async route => {
    const { query } = route.request().postDataJSON() as { query: string };
    if (!query.includes('MobileRemoteControl')) return route.fallback();
    const offer = {
      process: 'p1', revision: 1, actions: ['prompt', 'stop'], requests: [],
      stopTargets: [{ kind: 'end', process: 'p1', turn: null }],
    };
    await route.fulfill({ json: { data: { agentThreadControl: { thread: 'attention', offer } } } });
  });
  await page.goto('/code?thread=attention');
  const actions = page.getByRole('region', { name: 'Thread actions' });
  const menu = actions.getByRole('button', { name: 'Session controls' });
  await expect(menu).toBeVisible();
  await page.evaluate(async () => {
    document.documentElement.style.fontSize = '200%';
    await document.fonts.ready;
  });
  const footer = page.locator('.composer-footer');
  const inset = await actions.evaluate(el => el.clientWidth) - await footer.evaluate(el => el.clientWidth);
  for (const width of [296, 304, 320]) {
    await actions.evaluate((el, size) => { el.style.inlineSize = String(size) + 'px'; }, inset + width);
    await expect(footer).toHaveJSProperty('clientWidth', width);
    const tools = footer.getByRole('button');
    await expect(tools).toHaveCount(6);
    const boxes = await tools.evaluateAll(nodes => nodes.map(node => node.getBoundingClientRect().toJSON()));
    for (const [i, box] of boxes.entries()) {
      expect(box.width).toBeGreaterThanOrEqual(44);
      expect(box.height).toBeGreaterThanOrEqual(44);
      for (const other of boxes.slice(i + 1)) {
        expect(box.right <= other.left || other.right <= box.left || box.bottom <= other.top || other.bottom <= box.top).toBe(true);
      }
    }
    expect(boxes[2].top > boxes[0].bottom).toBe(width < 304);
    await page.screenshot({ path: info.outputPath('session-' + String(width) + '.png'), animations: 'disabled', scale: 'css' });
  }
  await menu.tap();
  await expect(page.getByRole('dialog', { name: 'Session controls' })).toBeVisible();
  expect(watch.pageErrors).toEqual([]);
});

test('DS-14: a refused phone draft still has a readable way back at double text size', async ({ page, context, watch }, info) => {
  await page.setViewportSize({ width: 320, height: 700 });
  await installDesktopShell(context, EVERY_STATE);
  await installCodeAnswers(context);
  const state = await followUps(page);
  await page.goto('/code?thread=attention');
  const actions = page.getByRole('region', { name: 'Thread actions' });
  const input = actions.getByRole('textbox', { name: 'Follow-up' });
  const send = actions.getByRole('button', { name: 'Send follow-up' });
  await input.fill('Run tests');
  await page.evaluate(async () => {
    document.documentElement.style.fontSize = '200%';
    await document.fonts.ready;
  });
  await send.tap();
  const status = actions.getByRole('status');
  await expect(status).toContainText('refused the action');
  await page.screenshot({ path: info.outputPath('recovery.png'), scale: 'css', animations: 'disabled' });
  await expect(status).toContainText('Edit and resend');
  await expect(input).toHaveValue('Run tests');
  await expect(input).toBeEditable();
  await expect(send).toBeEnabled();
  await expect(actions.getByRole('button', { name: /Retry same|Check follow-up status/ })).toHaveCount(0);
  const bar = page.getByRole('navigation', { name: 'Main' });
  expect(await status.evaluate(el => el.getBoundingClientRect().bottom)).toBeLessThanOrEqual(
    await bar.evaluate(el => el.getBoundingClientRect().top),
  );
  await expect(page.locator('.conversation-history')).toBeInViewport({ ratio: 0.99 });
  await input.fill('Check tests');
  expect(state.sent).toHaveLength(1);
  expect(watch.pageErrors).toEqual([]);
});
