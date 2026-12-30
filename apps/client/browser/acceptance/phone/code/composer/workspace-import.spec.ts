import type { Locator } from '@playwright/test';
import { installCodeAnswers } from '../../../../gallery/code-phone/answers';
import { ANDROID, expectPhoneFrame, IPHONE } from '../../../../gallery/code-phone/phone-frame';
import { onOperations } from '../../../../gallery/steps';
import { installDesktopShell } from '../../../../gallery/threads/desktop-shell';
import { EVERY_STATE } from '../../../../gallery/threads/scenario';
import { expect, test } from '../../../../test-hub';

const draft = 'Review the README first.';
const instruction = 'Clone https://github.com/acme/_demo.git into the current directory only if it is empty. '
  + 'If it contains files, stop and ask me. Do not overwrite anything or run setup scripts.';

async function checkDraftEnd(prompt: Locator, capture: (name: string) => Promise<unknown>) {
  await prompt.tap();
  await prompt.press('ControlOrMeta+a');
  await prompt.press('ArrowRight');
  await capture('prompt-end.png');
  const end = await prompt.evaluate((node: HTMLTextAreaElement) => ({
    caret: node.selectionStart, length: node.value.length, bottom: node.scrollTop + node.clientHeight,
    height: node.scrollHeight, padding: getComputedStyle(node).paddingBottom,
  }));
  await test.info().attach('draft-scroll', { body: JSON.stringify(end), contentType: 'application/json' });
  await expect.poll(() => prompt.evaluate((node: HTMLTextAreaElement) =>
    node.selectionStart === node.value.length && node.scrollTop + node.clientHeight >= node.scrollHeight - 1,
  )).toBe(true);
  await expect(prompt).toBeInViewport({ ratio: 1 });
}

async function reveal(item: Locator) {
  await item.evaluate(node => node.scrollIntoView({ block: 'center', behavior: 'instant' }));
  await expect(item).toBeInViewport({ ratio: 1 });
  await expect.poll(() => item.evaluate(node => {
    const box = node.getBoundingClientRect();
    const body = node.closest('.body');
    if (body) {
      const area = body.getBoundingClientRect();
      const fade = 1.5 * parseFloat(getComputedStyle(document.documentElement).fontSize);
      if (box.top < area.top + (body.hasAttribute('data-more-above') ? fade : 0)
        || box.bottom > area.bottom - (body.hasAttribute('data-more-below') ? fade : 0)) return null;
    }
    const x = box.left + box.width / 2;
    return {
      fits: node.scrollWidth <= node.clientWidth + 1,
      top: node.contains(document.elementFromPoint(x, box.top + 2)),
      bottom: node.contains(document.elementFromPoint(x, box.bottom - 2)),
    };
  })).toEqual({ fits: true, top: true, bottom: true });
}

async function openImport(dialog: Locator) {
  await dialog.getByRole('button', { name: /Anima-Workspaces/ }).tap();
  await dialog.getByText('Import from GitHub', { exact: true }).tap();
  const repo = dialog.getByLabel('GitHub repository', { exact: true });
  const review = dialog.getByRole('button', { name: 'Review supervised prompt' });
  const invalid = dialog.getByText('Use owner/repository without a URL or credentials.', { exact: true });
  await expect(repo).toHaveValue('');
  await expect(review).toBeDisabled();
  await expect(invalid).toHaveCount(0);
  await repo.fill('https://example.test/demo');
  await expect(review).toBeDisabled();
  await expect(invalid).toHaveAttribute('role', 'status');
  await reveal(invalid);
  return { repo, review, invalid };
}

for (const [width, height, theme, userAgent] of [[320, 740, 'dark', IPHONE], [390, 844, 'light', ANDROID]] as const) {
  test.describe('Phone desktop workspace import at ' + String(width) + 'px', () => {
    test.use({ signedIn: true, hasTouch: true, reducedMotion: 'reduce', userAgent, viewport: { width, height } });

    test('DS-14: validate a supervised import and preserve the unsent draft', async ({ context, page, watch, hub }, info) => {
      await context.addInitScript(choice => localStorage.setItem('anima.theme', choice), theme);
      await installDesktopShell(context, EVERY_STATE);
      await installCodeAnswers(context);
      let starts = 0;
      await onOperations(page, ['MobileRemoteStart', 'MobileHubStart', 'MobileRemotePrompt'], async route => {
        starts++;
        await route.abort();
      });
      const capture = (name: string) => page.screenshot({ path: info.outputPath(name), scale: 'css', animations: 'disabled' });
      await page.goto('/code?new');
      const prompt = page.getByLabel('First prompt', { exact: true });
      const choose = page.getByRole('button', { name: 'Choose project', exact: true });
      await expect(choose).toBeEnabled();
      if (width === 320) await page.evaluate(() => { document.documentElement.style.fontSize = '200%'; });
      await page.evaluate(() => document.fonts.ready);
      await expectPhoneFrame(page);
      await prompt.fill(draft);
      await choose.tap();
      const dialog = page.getByRole('dialog', { name: 'Project & agent' });
      const { repo, review, invalid } = await openImport(dialog);
      await capture('invalid-repository.png');
      await repo.fill('acme/_demo.git');
      await expect(invalid).toHaveCount(0);
      await expect(review).toBeEnabled();
      await reveal(review);
      expect(await review.evaluate(node => Math.min(node.getBoundingClientRect().height, node.getBoundingClientRect().width))).toBeGreaterThanOrEqual(44);
      await capture('review-import.png');
      await review.tap();
      await expect(dialog).toHaveCount(0);
      await expect(page.getByRole('heading', { name: 'New project', exact: true })).toBeVisible();
      await expect(page.getByLabel('Project name', { exact: true })).toHaveValue('project-demo');
      await expect(prompt).toHaveValue(instruction + '\n\n' + draft);
      await expect(page.getByText('Supervised', { exact: true })).toBeVisible();
      const start = page.getByRole('button', { name: 'Start thread', exact: true });
      await expect(start).toBeEnabled();
      await capture('returned.png');
      await reveal(start);
      expect(await start.evaluate(node => Math.min(node.getBoundingClientRect().height, node.getBoundingClientRect().width))).toBeGreaterThanOrEqual(44);
      await capture('supervised-draft.png');
      if (width === 320) await checkDraftEnd(prompt, capture);
      expect(starts).toBe(0);
      expect(hub.recording.foreignRequests).toBe(0);
      expect(watch.pageErrors).toEqual([]);
    });
  });
}
