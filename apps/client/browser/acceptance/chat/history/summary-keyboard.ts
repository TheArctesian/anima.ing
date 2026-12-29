import { expect, type Locator, type Page } from '@playwright/test';

export async function expectClearNotice(composer: Locator, replies: Locator) {
  const notice = composer.getByText(/^The estimated context is full/);
  await expect(notice).toBeInViewport({ ratio: 1 });
  await expect(replies.getByRole('button', { name: 'Copy reply' })).toBeInViewport({ ratio: 1 });
  // Check consecutive painted frames. Waiting for a passing frame would miss a collision during the first send.
  const frames = await composer.evaluate(async form => {
    const answer = form.closest('section')?.querySelector('article');
    if (!answer) throw new Error('Missing previous reply');
    const samples: number[] = [];
    const geometry = [];
    for (let index = 0; index < 3; index++) {
      await new Promise<void>(resolve => requestAnimationFrame(() => resolve()));
      const lane = form.closest('section')?.querySelector('[role="region"]');
      geometry.push([form, answer, lane].map(node => {
        if (!node) return null;
        const rect = node.getBoundingClientRect();
        return [rect.top, rect.bottom, node.scrollTop, node.scrollHeight, getComputedStyle(node).translate,
          document.fonts.status, node.getAnimations({ subtree: true }).map(a => a.constructor.name)];
      }));
      samples.push(form.getBoundingClientRect().top - answer.getBoundingClientRect().bottom);
    }
    return { samples, geometry };
  });
  expect(Math.min(...frames.samples)).toBeGreaterThanOrEqual(0);
  expect(Math.max(...frames.samples) - Math.min(...frames.samples), JSON.stringify(frames.geometry)).toBeLessThan(1);
}

export async function returnToMessage(page: Page, composer: Locator, message: Locator) {
  // Firefox needs keyboard navigation before a programmatically focused button shows its ring.
  const option = process.platform === 'darwin' && page.context().browser()?.browserType().name() === 'webkit';
  await message.focus();
  await page.keyboard.press(option ? 'Alt+Tab' : 'Tab');
  await expect(composer.getByRole('button', { name: 'Attach files' })).toBeFocused();
  await page.keyboard.press(option ? 'Alt+Shift+Tab' : 'Shift+Tab');
  await expect(message).toBeFocused();
}

export async function expectCancelRing(dialog: Locator) {
  const cancel = dialog.getByRole('button', { name: 'Cancel', exact: true });
  await expect(cancel).toBeFocused();
  await expect.poll(() => cancel.evaluate(node => {
    const swatch = document.createElement('span');
    swatch.hidden = true;
    swatch.style.color = 'var(--focus-ring)';
    node.append(swatch);
    const expected = getComputedStyle(swatch).color;
    swatch.remove();
    const style = getComputedStyle(node);
    return node.matches(':focus-visible') && style.outlineStyle === 'solid' && parseFloat(style.outlineWidth) > 0
      && style.outlineColor === expected;
  })).toBe(true);
}
