import type { Locator, Page, TestInfo } from '@playwright/test';
import { installCodeAnswers } from '../../../gallery/code-phone/answers';
import { hubScreens } from '../../../gallery/code-phone/hub-screens';
import { ANDROID, expectPhoneFrame, IPHONE } from '../../../gallery/code-phone/phone-frame';
import { installDesktopShell } from '../../../gallery/threads/desktop-shell';
import { EVERY_STATE } from '../../../gallery/threads/scenario';
import { HUB_ORIGIN } from '../../../synthetic/access';
import { expect, test } from '../../../test-hub';

// The footer stays fixed and the scroll body fades at both edges. A DOM-visible control can still be unreadable.
async function clearOfFade(control: Locator) {
  await expect.poll(() => control.evaluate(node => {
    const body = node.closest('.body');
    if (!body) throw new Error('Missing project sheet scroll area');
    const area = body.getBoundingClientRect();
    const fade = 1.5 * parseFloat(getComputedStyle(document.documentElement).fontSize); // --space-6
    const top = area.top + (body.hasAttribute('data-more-above') ? fade : 0);
    const bottom = area.bottom - (body.hasAttribute('data-more-below') ? fade : 0);
    const box = node.getBoundingClientRect();
    return box.top >= top && box.bottom <= bottom && box.left >= area.left && box.right <= area.right
      && node.scrollWidth <= node.clientWidth + 1 && box.height >= 44 && box.width >= 44;
  })).toBe(true);
}

async function warningAndLaunch(dialog: Locator) {
  const warning = dialog.getByRole('checkbox', { name: /uses the processor and the memory of the hub/ });
  const label = warning.locator('..');
  await label.evaluate(node => node.scrollIntoView({ block: 'center', behavior: 'instant' }));
  await clearOfFade(label);
  await expect(label).toContainText('On this hub, a session can make the hub slow.');
  await expect(warning).not.toBeChecked();
  const launch = dialog.getByRole('button', { name: 'Use hub · Supervised' });
  await expect(launch).toBeDisabled();
  await clearOfFade(launch);
}

async function toggleConsent(dialog: Locator, capture: (file: string) => Promise<Buffer>) {
  const keep = dialog.getByRole('checkbox', { name: 'Keep workspace on hub' });
  const consent = dialog.getByRole('checkbox', { name: /uses the processor and the memory of the hub/ });
  await expect(keep).toBeChecked();
  const option = process.platform === 'darwin' && test.info().project.name === 'webkit';
  await keep.press(option ? 'Alt+Tab' : 'Tab');
  await expect(consent).toBeFocused();
  await dialog.page().keyboard.press('Space');
  await expect(consent).toBeChecked();
  await expect(consent).toBeFocused();
  await expect(consent).toHaveCSS('outline-style', 'solid');
  await clearOfFade(consent.locator('..'));
  await expect(dialog.getByRole('button', { name: 'Use hub · Supervised' })).toBeEnabled();
  await capture('resource-consent.png');
  await consent.press('Space');
  await expect(consent).not.toBeChecked();
  await expect(keep).toBeChecked();
  await warningAndLaunch(dialog);
}

async function searchByTouch(dialog: Locator) {
  const search = dialog.getByRole('searchbox', { name: 'Find a project' });
  await search.evaluate(node => node.scrollIntoView({ block: 'center', behavior: 'instant' }));
  await clearOfFade(search);
  const point = await search.evaluate(node => {
    const box = node.getBoundingClientRect();
    const x = box.x + box.width / 2;
    const y = box.y + box.height / 2;
    if (document.elementFromPoint(x, y) !== node) throw new Error('Project search is covered');
    return { x, y };
  });
  await dialog.page().touchscreen.tap(point.x, point.y);
  await expect(search).toBeFocused();
}

function watchSignInWrites(page: Page) {
  const writes: string[] = [];
  page.on('request', request => {
    if (request.method() !== 'POST' || !request.url().endsWith('/graphql')) return;
    const { query } = request.postDataJSON() as { query: string };
    if (/mutation\s+CodeHubSignIn/.test(query)) writes.push(query);
  });
  return writes;
}

async function cancelRemoval(page: Page, info: TestInfo) {
  await page.goto(HUB_ORIGIN + '/code?new');
  await page.getByRole('button', { name: 'Choose project' }).tap();
  const dialog = page.getByRole('dialog', { name: 'Project & agent' });
  await dialog.getByText('Run on the hub', { exact: true }).tap();
  const account = dialog.getByRole('region', { name: 'Claude Code sign-in' });
  const toggle = account.getByRole('button', { name: /Sign-in from studio-mac/ });
  await expect(toggle).toHaveAttribute('aria-expanded', 'false');
  await toggle.tap();
  const remove = account.getByRole('button', { name: 'Remove from hub' });
  await remove.tap();
  const warning = account.getByText(/New sessions and bots using Claude Code on the hub will stop working/);
  await expect(warning).toContainText('The original stays on studio-mac.');
  await page.evaluate(() => document.fonts.ready);
  await account.evaluate(node => node.scrollIntoView({ block: 'center', behavior: 'instant' }));
  const cancel = account.getByRole('button', { name: 'Cancel' });
  const confirm = account.getByRole('button', { name: 'Remove sign-in' });
  await expectPhoneFrame(page);
  await clearOfFade(account);
  await page.screenshot({ path: info.outputPath('remove-warning.png'), scale: 'css', animations: 'disabled' });
  for (const action of [cancel, confirm]) {
    await expect(action).toBeEnabled();
    await expect(action).toBeInViewport({ ratio: 1 });
    const target = await action.evaluate(node => {
      const box = node.getBoundingClientRect();
      const hit = document.elementFromPoint(box.x + box.width / 2, box.y + box.height / 2);
      return { label: node.textContent, height: box.height, width: box.width, reachable: node.contains(hit) };
    });
    expect(target.height, String(target.label)).toBeGreaterThanOrEqual(44);
    expect(target.width, String(target.label)).toBeGreaterThanOrEqual(44);
    expect(target.reachable, String(target.label)).toBe(true);
  }
  await cancel.tap();
  await expect(confirm).toHaveCount(0);
  await expect(warning).toHaveCount(0);
  await expect(toggle).toHaveAttribute('aria-expanded', 'true');
  await expect(remove).toBeVisible();
  await expect(account.getByText('No connected computer offers a replacement sign-in.', { exact: true })).toBeVisible();
  await expect(account).not.toContainText('Sign in to Claude Code on a connected computer first.');
  await clearOfFade(account);
  await page.screenshot({ path: info.outputPath('removal-cancelled.png'), scale: 'css', animations: 'disabled' });
}

for (const [width, height, userAgent] of [[320, 568, IPHONE], [360, 800, ANDROID]] as const) {
  test.describe('Phone hub sheet at ' + String(width) + 'px', () => {
    test.use({ signedIn: true, hasTouch: true, reducedMotion: 'reduce', userAgent, viewport: { width, height } });

    test('DS-14: cancel removal of a copied hub sign-in without changing it', async ({ page, context, watch, hub }, info) => {
      await context.addInitScript(() => localStorage.setItem('anima.theme', 'dark'));
      await installDesktopShell(context, EVERY_STATE);
      await installCodeAnswers(context);
      const writes = watchSignInWrites(page);
      await cancelRemoval(page, info);
      expect(writes).toEqual([]);
      expect(hub.recording.foreignRequests).toBe(0);
      expect(watch.pageErrors).toEqual([]);
    });

    const cases = hubScreens.flatMap(screen => {
      const themes = screen.name === 'phone-hub' ? ['dark', 'light'] : ['dark'];
      return themes.map(theme => ({ screen, theme, suffix: theme === 'dark' ? '' : ' in light' }));
    });
    for (const { screen, theme, suffix } of cases) {
      test('DS-14: reach the resource warning and project controls in ' + screen.name + suffix, async ({ page, context, watch, hub }, info) => {
        await context.addInitScript((value: string) => localStorage.setItem('anima.theme', value), theme);
        await installDesktopShell(context, EVERY_STATE);
        await installCodeAnswers(context);
        const changes = watchSignInWrites(page);
        await screen.open(page);
        await expectPhoneFrame(page);
        await page.evaluate(() => document.fonts.ready);
        const dialog = page.getByRole('dialog', { name: 'Project & agent' });
        const confirm = dialog.getByRole('button', { name: 'Confirm copy' });
        const pending = screen.name === 'phone-hub-sign-in';
        await expect(confirm).toHaveCount(pending ? 1 : 0);
        const footer = dialog.getByRole('button', { name: 'Refresh targets' });
        const start = await footer.boundingBox();
        const body = dialog.locator(':scope > .body');
        const offset = await body.evaluate(node => node.scrollTop);
        const capture = (file: string) => page.screenshot({ path: info.outputPath(file), scale: 'css', animations: 'disabled' });
        await warningAndLaunch(dialog);
        await capture('resource-warning.png');
        if (!pending) await toggleConsent(dialog, capture);
        await searchByTouch(dialog);
        const option = process.platform === 'darwin' && info.project.name === 'webkit';
        await page.keyboard.press(option ? 'Alt+Tab' : 'Tab');
        const browse = dialog.getByRole('button', { name: 'Browse folders' });
        await expect(browse).toBeFocused();
        await capture('project-controls.png');
        expect(await browse.evaluate(node => node.matches(':focus-visible'))).toBe(true);
        await clearOfFade(browse);
        expect(await body.evaluate(node => node.scrollTop)).toBeGreaterThan(offset);
        await expect(footer).toBeInViewport({ ratio: 1 });
        expect(await footer.boundingBox()).toEqual(start);
        await expect(confirm).toHaveCount(pending ? 1 : 0);
        expect(changes).toHaveLength(0);
        expect(hub.recording.foreignRequests).toBe(0);
        expect(watch.pageErrors).toEqual([]);
      });
    }
  });
}
