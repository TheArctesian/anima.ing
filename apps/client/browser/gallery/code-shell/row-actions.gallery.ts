import { expect, test, type Locator } from '@playwright/test';
import { HUB_ORIGIN } from '../../synthetic/access';
import { installSyntheticHub } from '../../synthetic/synthetic-hub';
import { installDesktopShell } from '../threads/desktop-shell';
import { EVERY_STATE, IDS } from '../threads/scenario';

const PROJECT = 'a-very-long-project-name-for-the-device-dashboard';
const TITLE = 'Why does the gates run stop at limits?';

async function edges(locator: Locator): Promise<{ left: number; right: number; top: number; bottom: number }> {
  return locator.evaluate((element) => {
    const { left, right, top, bottom } = element.getBoundingClientRect();
    return { left, right, top, bottom };
  });
}

/** Whether a pointer at the middle of the words, at each tenth of their width, meets the words and not a layer over them. */
async function uncovered(locator: Locator): Promise<boolean> {
  return locator.evaluate((element) => {
    const { left, width, top, height } = element.getBoundingClientRect();
    return Array.from({ length: 9 }, (_, at) => left + (width * (at + 1)) / 10).every((x) => element.contains(document.elementFromPoint(x, top + height / 2)));
  });
}

interface Card {
  title: Locator;
  project: Locator;
  actions: Locator[];
}

async function checkCard({ title, project, actions }: Card, stacked: boolean) {
  const name = await edges(title);
  const folder = await edges(project);
  expect(await uncovered(title)).toBe(true);
  expect(await uncovered(project)).toBe(true);
  let previous = -Infinity;
  for (const [index, control] of actions.entries()) {
    const button = await edges(control);
    expect(previous).toBeLessThanOrEqual(button.left);
    previous = button.right;
    expect(button.bottom).toBeLessThanOrEqual(folder.top);
    if (stacked) expect(button.bottom).toBeLessThanOrEqual(name.top);
    else if (index === 0) expect(button.right).toBeLessThanOrEqual(name.left);
    else expect(name.right).toBeLessThanOrEqual(button.left);
  }
  if (stacked) expect(name.bottom).toBeLessThanOrEqual(folder.top);
}

for (const { width, textSize, stacked, root } of [
  { width: 800, textSize: 100, stacked: true },
  { width: 1280, textSize: 200, stacked: true },
  { width: 1280, textSize: 100, stacked: false },
  { width: 1280, textSize: 200, stacked: true, root: true },
]) {
  // TH181 keeps actions beside the title when space permits and above it in narrow inboxes.
  test(`desktop Code row keeps its title and project clear of actions at ${width}px with ${textSize}% ${root ? 'root ' : ''}text`, async ({ page }, info) => {
    await page.setViewportSize({ width, height: 900 });
    await installDesktopShell(page.context(), {
      ...EVERY_STATE,
      running: EVERY_STATE.running.map((row) => row['id'] === IDS.talked ? { ...row, folder: `/Users/you/${PROJECT}` } : row),
    });
    const hub = await installSyntheticHub(page.context(), {});
    await hub.signIn();
    await page.goto(`${HUB_ORIGIN}/code`);

    const inbox = page.getByRole('complementary', { name: 'Threads of this computer' });
    const row = inbox.getByRole('listitem').filter({ hasText: TITLE });
    const thread = row.getByRole('button', { name: new RegExp(PROJECT) });
    const project = thread.getByText(PROJECT, { exact: true });
    const title = thread.getByText(TITLE, { exact: true });
    const snooze = row.getByRole('button', { name: 'Snooze thread' });
    const settle = row.getByRole('button', { name: 'Settle thread' });
    const more = row.getByRole('button', { name: 'More actions' });
    await expect(project).toBeVisible();
    const baseSize = await settle.evaluate((button) => Number.parseFloat(getComputedStyle(button).fontSize));
    if (root) await page.evaluate((size) => document.documentElement.style.fontSize = String(size) + '%', textSize);
    else await page.evaluate((size) => document.documentElement.style.setProperty('--code-text-scale', String(size / 100)), textSize);
    await expect(settle).toHaveCSS('font-size', `${String(baseSize * textSize / 100)}px`);
    await page.evaluate(async () => {
      await document.fonts.ready;
      await new Promise<void>((resolve) => requestAnimationFrame(() => requestAnimationFrame(() => { resolve(); })));
    });
    const restingProject = await edges(project);
    const restingTitle = await edges(title);
    const actions = [row.getByRole('button', { name: 'Unpin thread' }), snooze, settle, more];
    const card = { title, project, actions };
    await title.hover({ position: { x: 4, y: 4 } });
    await settle.click({ trial: true });
    await row.screenshot({ path: info.outputPath('hover.png'), scale: 'css' });
    expect(await edges(project)).toEqual(restingProject);
    expect((await edges(title)).left).toBe(restingTitle.left);
    await checkCard(card, stacked);

    await page.mouse.move(width - 1, 1);
    await thread.focus();
    // WebKit's macOS keyboard mode uses Option+Tab to include buttons.
    const tab = process.platform === 'darwin' ? 'Alt+Tab' : 'Tab';
    for (const control of actions) {
      await page.keyboard.press(tab);
      await expect(control).toBeFocused();
    }
    await expect(more).toHaveCSS('outline-style', 'solid');
    await checkCard(card, stacked);
    await row.screenshot({ path: info.outputPath('keyboard.png'), scale: 'css' });
    await page.keyboard.press('Enter');
    const menu = page.getByRole('menu', { name: 'Thread actions' });
    await expect(menu.getByRole('menuitem', { name: 'Settle thread' })).toBeVisible();
    await expect(menu.getByRole('menuitem', { name: 'End the program' })).toBeVisible();
  });
}
