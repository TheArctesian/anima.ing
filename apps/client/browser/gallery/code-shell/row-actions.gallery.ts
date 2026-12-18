import { expect, test, type Locator } from '@playwright/test';
import { HUB_ORIGIN } from '../../synthetic/access';
import { installSyntheticHub } from '../../synthetic/synthetic-hub';
import { installDesktopShell } from '../threads/desktop-shell';
import { EVERY_STATE, IDS } from '../threads/scenario';
import { ON_TITLE } from './draft';

const PROJECT = 'a-very-long-project-name-for-the-device-dashboard';
const TITLE = 'Why does the gates run stop at limits?';

async function horizontalEdges(locator: Locator): Promise<{ left: number; right: number }> {
  return locator.evaluate((element) => {
    const { left, right } = element.getBoundingClientRect();
    return { left, right };
  });
}

/** Whether a pointer at the middle of the words, at each tenth of their width, meets the words and not a layer over them. */
async function uncovered(locator: Locator): Promise<boolean> {
  return locator.evaluate((element) => {
    const { left, width, top, height } = element.getBoundingClientRect();
    return Array.from({ length: 9 }, (_, at) => left + (width * (at + 1)) / 10).every((x) => element.contains(document.elementFromPoint(x, top + height / 2)));
  });
}

for (const { width, textSize } of [{ width: 800, textSize: 100 }, { width: 1280, textSize: 200 }]) {
  // The card of TH181: the title and the actions share the first line, the project has the second (TH61 kept a project on the first).
  test(`desktop Code row keeps its title and project clear of actions at ${width}px with ${textSize}% text`, async ({ page }) => {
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
    await page.evaluate((size) => document.documentElement.style.setProperty('--code-text-scale', String(size / 100)), textSize);
    await expect(settle).toHaveCSS('font-size', `${String(baseSize * textSize / 100)}px`);
    await page.evaluate(async () => {
      await document.fonts.ready;
      await new Promise<void>((resolve) => requestAnimationFrame(() => requestAnimationFrame(() => { resolve(); })));
    });
    const restingProject = await horizontalEdges(project);
    const restingTitle = await horizontalEdges(title);

    await thread.hover(ON_TITLE);
    await settle.click({ trial: true });
    expect(await horizontalEdges(project)).toEqual(restingProject);
    expect(await uncovered(project)).toBe(true);
    // The title gives way to the actions while they show, and keeps its start (200b4242f).
    expect((await horizontalEdges(title)).left).toBe(restingTitle.left);
    expect((await horizontalEdges(title)).right).toBeLessThanOrEqual((await horizontalEdges(snooze)).left);
    expect(await uncovered(title)).toBe(true);
    expect((await horizontalEdges(snooze)).right).toBeLessThanOrEqual((await horizontalEdges(settle)).left);
    expect((await horizontalEdges(settle)).right).toBeLessThanOrEqual((await horizontalEdges(more)).left);

    await page.mouse.move(width - 1, 1);
    await thread.focus();
    // WebKit's macOS keyboard mode uses Option+Tab to include buttons.
    const tab = process.platform === 'darwin' ? 'Alt+Tab' : 'Tab';
    for (const control of [row.getByRole('button', { name: 'Unpin thread' }), snooze, settle, more]) {
      await page.keyboard.press(tab);
      await expect(control).toBeFocused();
    }
    await expect(more).toHaveCSS('outline-style', 'solid');
    await page.keyboard.press('Enter');
    const menu = page.getByRole('menu', { name: 'Thread actions' });
    await expect(menu.getByRole('menuitem', { name: 'Settle thread' })).toBeVisible();
    await expect(menu.getByRole('menuitem', { name: 'End the program' })).toBeVisible();
  });
}
