import type { Page } from '@playwright/test';
import { expect, test } from '../../../../test-hub';
import { installCodeAnswers } from '../../../../gallery/code-phone/answers';
import { ANDROID, expectPhoneFrame, IPHONE } from '../../../../gallery/code-phone/phone-frame';
import { installDesktopShell } from '../../../../gallery/threads/desktop-shell';
import { EVERY_STATE } from '../../../../gallery/threads/scenario';
import { HUB_ORIGIN } from '../../../../synthetic/access';

const source = '11111111-1111-4111-8111-111111111111';
const labels = [
  { name: 'Zebra', program: 'codex' },
  { name: 'Calendar', program: 'claude_code', source },
  { name: 'Calendar', program: 'codex' },
];

async function inventory(page: Page) {
  const workspaces = labels.map((phoneProject, index) => {
    const workspace = '22222222-2222-4222-8222-22222222222' + String(index);
    return {
      workspace, request: '33333333-3333-4333-8333-33333333333' + String(index), phoneProject,
      action: { kind: 'prepare', storage_bytes: 2 ** 31 }, state: 'completed',
      receipt: { result: { workspace, generation: 0, phase: 'prepared' } },
    };
  });
  const agentSignInSources = ['codex', 'claude_code'].map(program => ({
    program, deviceId: source, state: 'SIGNED_IN', copy: 'PERMITTED',
  }));
  await page.route(HUB_ORIGIN + '/graphql', async route => {
    const query = route.request().postData();
    if (query?.includes('CodeWorkspaceInventory')) {
      const managedNodeWorkspaces = { device: 'dev-2', available: true, workspaces };
      return route.fulfill({ json: { data: { managedNodeWorkspaces } } });
    }
    if (query?.includes('CodeSignInSources')) return route.fulfill({ json: { data: { agentSignInSources } } });
    await route.fallback();
  });
}

async function capture(page: Page, name: string) {
  await expectPhoneFrame(page);
  await page.screenshot({ path: test.info().outputPath(name + '.png'), scale: 'css', animations: 'disabled' });
}

async function readableHeading(page: Page, name: string) {
  const heading = page.getByRole('heading', { name, exact: true });
  await expect(heading).toBeVisible();
  const layout = await heading.evaluate(el => {
    const range = document.createRange();
    range.selectNodeContents(el);
    return { lines: range.getClientRects().length, overflow: el.scrollWidth - el.clientWidth };
  });
  expect(layout.lines).toBeLessThanOrEqual(2);
  expect(layout.overflow).toBeLessThanOrEqual(1);
}

async function create(page: Page, width: number, keyboard: boolean) {
  await page.goto('/code');
  const shortcut = page.getByRole('button', { name: 'New project', exact: true });
  await expect(shortcut).toBeEnabled();
  if (width === 320) await page.evaluate(() => { document.documentElement.style.fontSize = '200%'; });
  await shortcut.evaluate(el => el.scrollIntoView({ block: 'center' }));
  await expect(shortcut).toBeInViewport({ ratio: 0.99 });
  expect(await shortcut.evaluate(el => el.clientHeight)).toBeGreaterThanOrEqual(44);
  await capture(page, 'shortcut');
  if (keyboard) {
    await shortcut.focus();
    await page.keyboard.down('Space');
    try {
      await expect(shortcut).toBeFocused();
      await capture(page, 'pressed');
    } finally { await page.keyboard.up('Space'); }
  } else {
    const press = await shortcut.evaluateHandle(el => {
      const events: string[] = [];
      el.addEventListener('pointerdown', event => {
        if (event.isTrusted && event instanceof PointerEvent && event.isPrimary && event.buttons === 1) {
          events.push(event.pointerType);
        }
      }, { once: true });
      return events;
    });
    await shortcut.tap();
    expect(await press.jsonValue()).toEqual(['touch']);
    await press.dispose();
  }
  await readableHeading(page, 'New project');
  await expect(page.getByLabel('Project name', { exact: true })).toHaveValue('');
  await capture(page, 'creation');
}

async function pick(page: Page, index: string, program: string, name: string) {
  const projects = page.getByLabel('Open saved project');
  await projects.selectOption(index);
  await expect(projects).toHaveValue('');
  await readableHeading(page, 'Saved project');
  await expect(page.getByLabel('Project name', { exact: true })).toHaveValue(name);
  await expect(page.getByLabel('Run on', { exact: true }).locator('option:checked')).toHaveText('build-box · ' + program);
  await expect(page.getByLabel('Sign-in source')).toHaveValue(program === 'Codex' ? '' : source);
  const open = page.getByRole('button', { name: 'Open project', exact: true });
  await expect(open).toBeEnabled();
  if (index === '1') {
    await projects.evaluate(el => el.closest('header')?.scrollIntoView({ block: 'start' }));
    await capture(page, 'saved');
  }
  await open.evaluate(el => el.scrollIntoView({ block: 'center' }));
  await expect(open).toBeInViewport({ ratio: 0.99 });
  await capture(page, 'project-' + index);
}

for (const [width, height, theme, userAgent] of [
  [320, 700, 'dark', ANDROID], [390, 844, 'light', IPHONE], [600, 800, 'dark', ANDROID],
] as const) {
  test.describe('Inbox projects at ' + String(width) + 'px ' + theme, () => {
    test.use({ signedIn: true, hasTouch: true, userAgent, reducedMotion: 'reduce', viewport: { width, height } });
    test.beforeEach(async ({ page, context }) => {
      await installDesktopShell(context, EVERY_STATE);
      await installCodeAnswers(context);
      await page.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
    });

    test('create a new project without a saved project picker when no workspace is offered', async ({ page, watch }) => {
      await create(page, width, true);
      await expect(page.getByLabel('Open saved project')).toHaveCount(0);
      await expect(page.getByLabel('First prompt')).toBeEditable();
      expect(watch.pageErrors).toEqual([]);
    });

    test('distinguish same-name projects by agent and sign-in when switching repeatedly', async ({ page, watch }) => {
      await inventory(page);
      await create(page, width, width === 600);
      const projects = page.getByLabel('Open saved project');
      await expect(projects).toBeEnabled();
      await expect(projects.locator('option')).toHaveText([
        'Choose a project', 'Calendar · build-box · Codex · Local sign-in',
        'Calendar · build-box · Claude Code · Computer · 111111', 'Zebra · build-box · Codex · Local sign-in',
      ]);
      if (width === 600) {
        await page.getByRole('button', { name: 'Back to Code' }).press('Tab');
        await expect(projects).toBeFocused();
      } else await projects.tap();
      await expect(projects).toBeInViewport({ ratio: 0.99 });
      expect(await projects.evaluate(el => el.getBoundingClientRect().height)).toBeGreaterThanOrEqual(44);
      await capture(page, 'picker');
      await pick(page, '1', 'Claude Code', 'Calendar');
      await pick(page, '0', 'Codex', 'Calendar');
      await pick(page, '2', 'Codex', 'Zebra');
      expect(watch.pageErrors).toEqual([]);
    });
  });
}
