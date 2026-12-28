import type { Locator } from '@playwright/test';
import { HUB_ORIGIN } from '../../../../synthetic/access';
import { expect, test } from '../../../../test-hub';
import { ANDROID, expectPhoneFrame } from '../../../../gallery/code-phone/phone-frame';
import { installCodeAnswers } from '../../../../gallery/code-phone/answers';
import { installDesktopShell } from '../../../../gallery/threads/desktop-shell';
import { EVERY_STATE } from '../../../../gallery/threads/scenario';

test.use({ userAgent: ANDROID, signedIn: true, hasTouch: true, reducedMotion: 'reduce' });

async function readableLines(reply: Locator) {
  return reply.evaluate(node => {
    const history = node.closest('.conversation-history');
    if (!history) throw new Error('Missing conversation history');
    const box = history.getBoundingClientRect();
    // WebKit includes collapsed whitespace beyond the edge of a wrapped line.
    // Check every word in the reply, including the bold first sentence.
    const words: Range[] = [];
    const walker = document.createTreeWalker(node, NodeFilter.SHOW_TEXT);
    for (let text = walker.nextNode(); text; text = walker.nextNode()) {
      for (const word of (text.textContent ?? '').matchAll(/\S+/gu)) {
        const range = document.createRange();
        range.setStart(text, word.index);
        range.setEnd(text, word.index + word[0].length);
        words.push(range);
      }
    }
    const lines = () => words.flatMap(range => [...range.getClientRects()]);
    const visible = (rect: DOMRect) => rect.top >= box.top && rect.bottom <= box.bottom &&
      node.contains(document.elementFromPoint(rect.left + rect.width / 2, rect.top + rect.height / 2));
    const before = lines();
    const end = before.at(-1);
    const lastVisible = end !== undefined && visible(end);
    const firstVisible = before.filter(visible);
    const fullLines = new Set(firstVisible.map(rect => Math.round(rect.top))).size;
    const atEnd = history.scrollTop;
    // Center each fragment in turn. A clipped scroll region can report a fully
    // visible container while no entire line of its contents can be read.
    const allReachable = before.every((rect, index) => {
      history.scrollTop = atEnd + rect.top + rect.height / 2 - box.top - box.height / 2;
      const fragment = lines()[index];
      return fragment !== undefined && visible(fragment);
    });
    history.scrollTop = atEnd;
    return { lastVisible, fullLines, allReachable };
  });
}

async function swipeDraft(input: Locator, up: boolean) {
  const page = input.page();
  const box = await input.boundingBox();
  if (!box) throw new Error('Missing draft field');
  const session = await page.context().newCDPSession(page);
  const point = (delta: number) => [{ x: box.x + box.width / 2, y: box.y + box.height / 2 + (up ? -delta : delta) }];
  try {
    await session.send('Input.dispatchTouchEvent', { type: 'touchStart', touchPoints: point(0) });
    for (const distance of [18, 36, 54, 72, 90, 108]) {
      await session.send('Input.dispatchTouchEvent', { type: 'touchMove', touchPoints: point(distance) });
    }
    await session.send('Input.dispatchTouchEvent', { type: 'touchEnd', touchPoints: [] });
  } finally {
    await session.detach();
  }
}

function draftPosition(input: Locator) {
  return input.evaluate((field: HTMLTextAreaElement) => {
    const style = getComputedStyle(field);
    const trailing = parseFloat(style.paddingBottom) + (parseFloat(style.lineHeight) - parseFloat(style.fontSize)) / 2;
    return {
      caret: field.selectionStart,
      first: field.scrollTop <= trailing,
      last: field.scrollHeight - field.clientHeight - field.scrollTop <= trailing + 1,
      clear: [2, field.clientHeight - 2].every(y => {
        const box = field.getBoundingClientRect();
        return document.elementFromPoint(box.left + box.width / 2, box.top + y) === field;
      }),
    };
  });
}

async function settledEdit(input: Locator) {
  const page = input.page();
  const position = () => draftPosition(input);
  // A fast swipe can keep scrolling after the first correct frame.
  const settled = await input.evaluate(async field => {
    for (let frame = 0; frame < 24; frame++) await new Promise(requestAnimationFrame);
    return field.scrollHeight - field.clientHeight - field.scrollTop;
  });
  expect(settled).toBeLessThanOrEqual(1);
  await page.screenshot({ path: test.info().outputPath('edited.png'), scale: 'css' });
  await page.mouse.wheel(0, -120);
  await expect.poll(position).toMatchObject({ first: true, clear: true });
  await page.mouse.wheel(0, 120);
  await expect.poll(position).toMatchObject({ last: true, clear: true });
}

async function readDraft(input: Locator) {
  const page = input.page();
  const position = () => draftPosition(input);
  // Exercise a wheel on the draft before a tap or keyboard moves the caret.
  await input.hover();
  await expect.poll(position).toMatchObject({ first: true, clear: true });
  await page.mouse.wheel(0, 120);
  await expect.poll(position).toMatchObject({ last: true, clear: true });
  await page.mouse.wheel(0, -120);
  await expect.poll(position).toMatchObject({ first: true, clear: true });
  await input.tap({ position: { x: 18, y: 26 } });
  await expect(input).toBeFocused();
  await page.keyboard.press('Home');
  await expect.poll(position).toMatchObject({ first: true, clear: true });
  await page.keyboard.press('ArrowDown');
  await expect.poll(async () => (await position()).caret).toBeGreaterThanOrEqual('Explain '.length);
  // In macOS WebKit End scrolls to the end without moving the caret.
  await page.keyboard.press('End');
  await expect.poll(position).toMatchObject({ last: true, clear: true });
  await page.screenshot({ path: test.info().outputPath('end.png'), scale: 'css' });
  // End can scroll or move the caret. From the right edge, Up can land
  // on the shared wrap offset. Start inside the second word on every OS.
  const inside = 'Explain ch'.length;
  await input.evaluate((field: HTMLTextAreaElement, at) => field.setSelectionRange(at, at), inside);
  await expect.poll(position).toMatchObject({ caret: inside, last: true, clear: true });
  await page.keyboard.press('ArrowUp');
  await expect.poll(async () => (await position()).caret).toBeLessThan('Explain '.length);
  await page.keyboard.press('Home');
  await expect.poll(position).toMatchObject({ first: true, clear: true });
  if (test.info().project.name === 'chromium') {
    await swipeDraft(input, true);
    await expect.poll(position).toMatchObject({ last: true, clear: true });
    await swipeDraft(input, false);
    await expect.poll(position).toMatchObject({ first: true, clear: true });
  }
  await page.keyboard.press('ArrowDown');
  await page.keyboard.press('End');
  await expect.poll(position).toMatchObject({ last: true, clear: true });
  await input.tap({ position: { x: 195, y: 30 } });
  await expect.poll(position).toMatchObject({ caret: 'Explain changes'.length, last: true, clear: true });
  await page.keyboard.type('!');
  await expect(input).toHaveValue('Explain changes!');
  await page.evaluate(() => new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve))));
  await expect.poll(position).toMatchObject({ caret: 'Explain changes!'.length, last: true, clear: true });
  await settledEdit(input);
  await page.keyboard.press('ArrowUp');
  await page.keyboard.press('Home');
  await expect.poll(position).toMatchObject({ first: true, clear: true });
  await input.evaluate((field: HTMLTextAreaElement) => field.setSelectionRange(1, 1));
  await page.keyboard.type('x');
  await expect(input).toHaveValue('Exxplain changes!');
  await page.evaluate(() => new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve))));
  await expect.poll(position).toMatchObject({ caret: 2, first: true, clear: true });
  await page.keyboard.press('Backspace');
  await expect(input).toHaveValue('Explain changes!');
  await expect.poll(position).toMatchObject({ caret: 1, first: true, clear: true });
}

for (const height of [700, 568]) {
  test('DS-10: read the final reply above the Android composer at 200% text and 320 by ' + String(height), async ({ page, context, watch }, info) => {
    await page.setViewportSize({ width: 320, height });
    await installDesktopShell(context, EVERY_STATE);
    await installCodeAnswers(context);
    await context.addInitScript(() => localStorage.setItem('anima.theme', 'dark'));
    const submissions: string[] = [];
    page.on('request', request => {
      if (request.url() === HUB_ORIGIN + '/graphql' && request.postData()?.includes('MobileRemotePrompt')) {
        submissions.push(request.url());
      }
    });
    await page.goto('/code?thread=attention');
    const input = page.getByRole('textbox', { name: 'Follow-up' });
    await expect(input).toBeEditable();
    await page.evaluate(async () => {
      document.documentElement.style.fontSize = '200%';
      await document.fonts.ready;
      await new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)));
    });
    await expectPhoneFrame(page);
    const reply = page.getByRole('list', { name: 'Recent messages' }).getByText(/The total stays on one line/);
    await expect(reply).toContainText('390 and 720 px.');
    await page.screenshot({ path: info.outputPath('last.png'), scale: 'css' });
    const lines = await readableLines(reply);
    expect(lines.lastVisible).toBe(true);
    expect(lines.fullLines).toBeGreaterThanOrEqual(height === 700 ? 3 : 1);
    expect(lines.allReachable).toBe(true);
    const bar = await page.getByRole('navigation', { name: 'Main' }).evaluate(node => node.getBoundingClientRect().top);
    let previous = 0;
    for (const name of ['Add attachment', 'Continue', 'Run tests', 'Explain', 'Send follow-up']) {
      const button = page.getByRole('button', { name, exact: true });
      const box = await button.evaluate(node => {
        const { left, right, bottom, width, height } = node.getBoundingClientRect();
        return { left, right, bottom, width, height };
      });
      expect(box.left).toBeGreaterThanOrEqual(previous);
      expect(box.width).toBeGreaterThanOrEqual(44);
      expect(box.height).toBeGreaterThanOrEqual(44);
      expect(box.bottom).toBeLessThanOrEqual(bar);
      previous = box.right;
    }
    expect(previous).toBeLessThanOrEqual(320);
    await page.getByRole('button', { name: 'Explain', exact: true }).tap();
    await expect(input).toHaveValue('Explain changes');
    const send = page.getByRole('button', { name: 'Send follow-up' });
    await expect(send).toBeEnabled();
    await page.screenshot({ path: info.outputPath('draft.png'), scale: 'css' });
    expect(await send.evaluate(node => node.getBoundingClientRect().bottom)).toBeLessThanOrEqual(bar);
    await expect.poll(async () => (await readableLines(reply)).lastVisible).toBe(true);
    if (height === 568) {
      await readDraft(input);
      expect((await readableLines(reply)).allReachable).toBe(true);
      await expect(input).toHaveValue('Explain changes!');
      expect(await send.evaluate(node => node.getBoundingClientRect().bottom)).toBeLessThanOrEqual(bar);
    }
    expect(submissions).toEqual([]);
    await expectPhoneFrame(page);
    expect(watch.pageErrors).toEqual([]);
  });
}
