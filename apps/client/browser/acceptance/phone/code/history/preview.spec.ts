import type { BrowserContext, Locator, Page } from '@playwright/test';
import { expect, test } from '../../../../test-hub';
import { installDesktopShell } from '../../../../gallery/threads/desktop-shell';
import { EVERY_STATE } from '../../../../gallery/threads/scenario';
import { installCodeAnswers } from '../../../../gallery/code-phone/answers';
import { expectPhoneFrame, IPHONE } from '../../../../gallery/code-phone/phone-frame';
import { HUB_ORIGIN } from '../../../../synthetic/access';

const android = 'Mozilla/5.0 (Linux; Android 16; Pixel 9) AppleWebKit/537.36 Mobile Safari/537.36';
const workspace = { workspace: '0190a000-0000-7000-8002-000000000003', generation: 1, ready: true, enabled: true };
const endpoint = '0190a000-0000-7000-8002-000000000004';
const action = 'https://' + endpoint.replaceAll('-', '') + '.preview.invalid/.anima/handoff';
const token = 'A'.repeat(43);
test.use({ hasTouch: true, signedIn: true, reducedMotion: 'reduce' });

async function installPreview(context: BrowserContext, readable = () => true) {
  await installDesktopShell(context, EVERY_STATE);
  await installCodeAnswers(context);
  await context.route(HUB_ORIGIN + '/graphql', async route => {
    const { query, variables } = route.request().postDataJSON() as { query: string; variables: { device?: string; endpoint?: string } };
    if (query.includes('CodeNodeWorkspaces')) {
      return route.fulfill({ json: { data: { managedCodeWorkspaces: [workspace] } } });
    }
    if (query.includes('CodeNodePreviews')) {
      if (!readable()) return route.fulfill({ json: { data: { managedCodePreviews: {} } } });
      const grant = { ...workspace, endpoint, device: variables.device, port: 3000, revoked: false, expiresAt: '2030-01-01T00:00:00Z' };
      return route.fulfill({ json: { data: { managedCodePreviews: [grant] } } });
    }
    if (query.includes('CodeNodePreviewHandoff') && variables.endpoint === endpoint) {
      return route.fulfill({ json: { data: { managedCodePreviewHandoff: { action, token, method: 'POST' } } } });
    }
    return route.fallback();
  });
}

interface Invocation { command: string; args: { id?: string } }
async function interceptPreview(page: Page, refuseOnce = false) {
  const calls: Invocation[] = [];
  let release!: () => void;
  const opening = new Promise<void>(resolve => { release = resolve; });
  await page.exposeFunction('previewRequest', (call: Invocation) => {
    calls.push(call);
    if (call.command === 'mobile_preview_open') {
      if (refuseOnce) {
        refuseOnce = false;
        throw new Error('Synthetic launch failure');
      }
      return opening;
    }
    return Promise.resolve();
  });
  await page.evaluate(() => {
    const shell = window as unknown as {
      __TAURI_INTERNALS__: { invoke: (command: string, args: Invocation['args']) => Promise<unknown> };
      previewRequest: (call: Invocation) => Promise<void>;
    };
    const bridge = shell.__TAURI_INTERNALS__;
    const invoke = bridge.invoke.bind(bridge);
    bridge.invoke = (command, args) => command.includes('preview') ? shell.previewRequest({ command, args }) : invoke(command, args);
  });
  return { calls, release };
}

async function uncovered(input: Locator) {
  await expect.poll(() => input.evaluate(el => {
    const { x, y, width, height } = el.getBoundingClientRect();
    // Probe inside the curved button and check every edge against fixed navigation.
    const hit = (dx: number, dy: number) => el.contains(document.elementFromPoint(x + dx, y + dy));
    const visible = hit(width / 2, 2) && hit(width / 2, height - 2) && hit(2, height / 2) && hit(width - 2, height / 2);
    return visible && Math.min(width, height) >= 44 ? true : { x, y, width, height, visible };
  }), { timeout: 3000 }).toBe(true);
}

async function resumeDraft(page: Page, input: Locator, width: number, path: string) {
  await uncovered(input);
  await expect(input).not.toBeFocused();
  const send = page.getByRole('button', { name: 'Start thread', exact: true });
  const agent = page.getByRole('button', { name: 'Choose agent and access' });
  await uncovered(send);
  await input.tap();
  const caret = await input.evaluate(el => (el as HTMLTextAreaElement).selectionStart);
  await page.setViewportSize({ width, height: 440 });
  await expect(input).toBeFocused();
  await uncovered(input);
  const draft = 'Check the billing page';
  await input.press('!');
  await expect(input).toHaveValue(draft.slice(0, caret) + '!' + draft.slice(caret));
  await uncovered(agent);
  await uncovered(send);
  await page.screenshot({ path, scale: 'css', animations: 'disabled' });
  // Prioritise the draft when there is less space than the full composer needs.
  await page.setViewportSize({ width, height: 240 });
  await uncovered(input);
  await expect(input).toBeFocused();
  await page.setViewportSize({ width, height: 440 });
  await uncovered(input);
  await uncovered(agent);
  await uncovered(send);
  await page.setViewportSize({ width, height: 800 });
  await uncovered(input);
  await uncovered(send);
  await expect(input).toBeFocused();
  await expect(input).toHaveValue(draft.slice(0, caret) + '!' + draft.slice(caret));
}

async function target(button: Locator) {
  await button.evaluate(el => el.scrollIntoView({ block: 'center', behavior: 'instant' }));
  await expect.poll(() => button.evaluate(el => {
    const { x, y, width, height } = el.getBoundingClientRect();
    const hit = [0.1, 0.9].every(a => [0.1, 0.9].every(b => el.contains(document.elementFromPoint(x + width * a, y + height * b))));
    return hit && Math.min(width, height) >= 44 ? true : { x, y, width, height, hit };
  }), { timeout: 2500 }).toBe(true);
}

async function headerTarget(button: Locator) {
  await expect(button).toBeInViewport({ ratio: 1 });
  expect(await button.evaluate(el => {
    const { x, y, width, height } = el.getBoundingClientRect();
    // The four corners are outside the round header buttons.
    const points = [[0.1, 0.5], [0.9, 0.5], [0.5, 0.1], [0.5, 0.9], [0.5, 0.5]] as const;
    return Math.min(width, height) >= 44 && points.every(([a, b]) =>
      el.contains(document.elementFromPoint(x + width * a, y + height * b)));
  })).toBe(true);
}

async function checkLaunchHeader(page: Page) {
  const title = page.getByRole('heading', { name: 'Anima Code', exact: true });
  await expect(title).toBeInViewport({ ratio: 1 });
  await headerTarget(page.getByRole('button', { name: 'History', exact: true }));
  await headerTarget(page.getByRole('button', { name: 'New thread', exact: true }));
  expect(await title.evaluate(el => {
    const bounds = el.getBoundingClientRect();
    const text = el.firstChild as Text;
    return Array.from(text.data.matchAll(/\S+/g), word => {
      const range = document.createRange();
      range.setStart(text, word.index);
      range.setEnd(text, word.index + word[0].length);
      const rects = range.getClientRects();
      const rect = rects.item(0);
      return rects.length === 1 && rect !== null && rect.left >= bounds.left - 1 && rect.right <= bounds.right + 1;
    });
  })).toEqual([true, true]);
}

for (const [device, userAgent, width] of [['iPhone', IPHONE, 320], ['Android', android, 360]] as const) {
  test.describe(device + ' workspace preview', () => {
    test.use({ userAgent, viewport: { width, height: 800 } });
    test('leaving during launch closes the late mobile preview and preserves the draft', async ({ page, context, watch, hub }, info) => {
      await installPreview(context);
      const popups: Page[] = [];
      page.on('popup', popup => popups.push(popup));
      await page.goto('/code?new');
      const input = page.getByRole('textbox', { name: 'First prompt' });
      await input.fill('Check the billing page');
      const { calls, release } = await interceptPreview(page);
      await page.getByRole('button', { name: 'History', exact: true }).tap();
      await page.getByRole('button', { name: 'Code on a node' }).tap();
      const node = page.getByRole('region', { name: 'Code on a node' });
      await expect(node.getByRole('textbox', { name: 'Describe the coding task' })).toBeEnabled();
      await node.locator('button.node-settings[aria-expanded="false"]').tap();
      const panel = node.getByRole('region', { name: 'Workspace previews' });
      const prepare = panel.getByRole('button', { name: 'Prepare preview on port 3000' });
      await expect(prepare).toBeVisible();
      await page.evaluate(async doubled => {
        if (doubled) document.documentElement.style.fontSize = '200%';
        await document.fonts.ready;
      }, width === 320);
      await prepare.evaluate(el => el.scrollIntoView({ block: 'center', behavior: 'instant' }));
      await page.screenshot({ path: info.outputPath('prepare.png'), scale: 'css', animations: 'disabled' });
      await target(panel.getByRole('button', { name: 'Prepare', exact: true }));
      await target(prepare);
      await prepare.tap();
      const open = panel.getByRole('button', { name: 'Open preview on port 3000' });
      await expect(open).toBeVisible();
      await expect(panel.getByRole('button', { name: /Forward port/ })).toHaveCount(0);
      await expectPhoneFrame(page);
      await page.screenshot({ path: info.outputPath('actions.png'), scale: 'css', animations: 'disabled' });
      await target(panel.getByRole('button', { name: 'Close preview on port 3000' }));
      await target(open);
      expect(await panel.evaluate(el => el.scrollWidth <= el.clientWidth + 1)).toBe(true);
      await page.screenshot({ path: info.outputPath('ready.png'), scale: 'css', animations: 'disabled' });
      await headerTarget(node.getByRole('button', { name: 'Refresh nodes' }));
      await headerTarget(node.getByRole('button', { name: 'Close settings' }));
      await headerTarget(node.getByRole('button', { name: 'Close and return to Code' }));
      await open.tap();
      await expect.poll(() => calls.length).toBe(1);
      const id = calls[0]?.args.id;
      expect(id).toEqual(expect.any(String));
      expect(calls).toEqual([{ command: 'mobile_preview_open', args: { id, endpoint, action, token } }]);
      await node.getByRole('button', { name: 'Close and return to Code' }).tap();
      await expect(input).toHaveValue('Check the billing page');
      const close = { command: 'mobile_preview_close', args: { id } };
      await expect.poll(() => calls.slice(1)).toEqual([close]);
      release();
      await expect.poll(() => calls.slice(1)).toEqual([close, close]);
      await expectPhoneFrame(page);
      await page.screenshot({ path: info.outputPath('returned.png'), scale: 'css', animations: 'disabled' });
      await checkLaunchHeader(page);
      await resumeDraft(page, input, width, info.outputPath('typing.png'));
      expect(popups).toHaveLength(0);
      expect(hub.recording.foreignRequests).toBe(0);
      expect(watch.pageErrors).toEqual([]);
    });
  });
}

test.describe('Phone preview recovery', () => {
  test.use({ userAgent: IPHONE, viewport: { width: 390, height: 844 } });
  test('resolve only the recovered preview error and retry with a fresh window', async ({ page, context, watch, hub }, info) => {
    let readable = false;
    let reads = 0;
    await installPreview(context, () => { reads++; return readable; });
    await page.goto('/code?new');
    const { calls, release } = await interceptPreview(page, true);
    await page.getByRole('button', { name: 'History', exact: true }).tap();
    await page.getByRole('button', { name: 'Code on a node' }).tap();
    const node = page.getByRole('region', { name: 'Code on a node' });
    await expect(node.getByRole('textbox', { name: 'Describe the coding task' })).toBeEnabled();
    await node.locator('button.node-settings[aria-expanded="false"]').tap();
    const panel = node.getByRole('region', { name: 'Workspace previews' });
    const alert = panel.getByRole('alert');
    await expect(alert).toHaveText('The preview list could not be read.');
    readable = true;
    const prepare = panel.getByRole('button', { name: 'Prepare preview on port 3000' });
    await expect(prepare).toBeVisible({ timeout: 10000 });
    await target(prepare);
    await page.screenshot({ path: info.outputPath('list-recovered.png'), scale: 'css', animations: 'disabled' });
    await expect(alert).toHaveCount(0);
    await prepare.tap();
    const open = panel.getByRole('button', { name: 'Open preview on port 3000' });
    await open.tap();
    await expect(alert).toContainText('The preview could not open.');
    const attempts = reads;
    await expect.poll(() => reads, { timeout: 10000 }).toBeGreaterThan(attempts);
    await expect(alert).toContainText('The preview could not open.');
    await page.screenshot({ path: info.outputPath('launch-failed.png'), scale: 'css', animations: 'disabled' });
    await prepare.tap();
    await expect(alert).toHaveCount(0);
    release();
    await open.tap();
    await expect.poll(() => calls.map(call => call.command)).toEqual(['mobile_preview_open', 'mobile_preview_close', 'mobile_preview_open']);
    expect(calls[1]?.args.id).toBe(calls[0]?.args.id);
    expect(calls[2]?.args.id).not.toBe(calls[0]?.args.id);
    await expectPhoneFrame(page);
    expect(hub.recording.foreignRequests).toBe(0);
    expect(watch.pageErrors).toEqual([]);
  });
});
