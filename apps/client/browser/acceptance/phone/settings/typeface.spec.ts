import { expect, test } from '../../../test-hub';

test.use({ signedIn: true, hasTouch: true, reducedMotion: 'reduce' });

// At large text sizes the name may wrap between Open and Dyslexic, never within Dyslexic.
function linesOfDyslexic(button: Element): number {
  const text = document.createTreeWalker(button, NodeFilter.SHOW_TEXT);
  for (let part = text.nextNode(); part; part = text.nextNode()) {
    const start = part.textContent?.indexOf('Dyslexic') ?? -1;
    if (start < 0) continue;
    const range = document.createRange();
    range.setStart(part, start);
    range.setEnd(part, start + 'Dyslexic'.length);
    return range.getClientRects().length;
  }
  return 0;
}

for (const [width, height, theme] of [[320, 640, 'dark'], [390, 844, 'light']] as const) {
  test(`UI-020 MOB-010: switch phone typefaces independently after navigation reflows at ${width}px`, async ({ page, watch }, info) => {
    await page.setViewportSize({ width, height });
    await page.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
    await page.goto('/settings#settings-appearance');
    const ui = page.getByRole('radiogroup', { name: 'Interface font' });
    const mono = page.getByRole('radiogroup', { name: 'Monospace font' });
    const read = ui.getByRole('radio', { name: 'OpenDyslexic' });
    const code = mono.getByRole('radio', { name: 'OpenDyslexic' });
    const standard = ui.getByRole('radio', { name: 'IBM Plex Sans' });
    const root = page.locator('html');
    await expect(standard).toBeChecked();
    if (width === 320) await page.evaluate(() => { document.documentElement.style.fontSize = '200%'; });

    const review = async (group: typeof ui, state: string) => {
      await group.evaluate(async node => {
        await document.fonts.ready;
        node.scrollIntoView({ block: 'center' });
      });
      await page.screenshot({ path: info.outputPath(state + '.png'), animations: 'disabled', scale: 'css' });
      const buttons = group.getByRole('radio');
      await expect(buttons).toHaveCount(2);
      expect(await group.getByRole('radio', { name: 'OpenDyslexic' }).evaluate(linesOfDyslexic)).toBe(1);
      for (const radio of await buttons.all()) {
        expect(await radio.evaluate(node => {
          const box = node.getBoundingClientRect();
          const nav = document.querySelector('#main-nav')?.getBoundingClientRect();
          return nav && box.top >= 0 && box.bottom <= nav.top && box.left >= 0 && box.right <= innerWidth
            && box.width >= 44 && box.height >= 44 && node.scrollWidth <= node.clientWidth + 1
            && node.contains(document.elementFromPoint(box.x + box.width / 2, box.y + box.height / 2));
        }), await radio.textContent() ?? state).toBe(true);
      }
    };

    await review(ui, 'interface');
    const font = () => read.evaluate(node => getComputedStyle(node).fontFamily);
    const original = await font();
    await read.tap();
    await expect(read).toBeChecked();
    await expect.poll(font).not.toBe(original);
    await expect(mono.getByRole('radio', { name: 'IBM Plex Mono' })).toBeChecked();
    await review(mono, 'monospace');
    await code.tap();
    await expect(code).toBeChecked();
    await review(ui, 'both');
    await standard.tap();
    await expect(standard).toBeChecked();
    await expect.poll(font).toBe(original);
    await page.reload();
    await expect(standard).toBeChecked();
    await expect(code).toBeChecked();
    await expect(root).toHaveAttribute('data-font-mono', 'opendyslexic');
    await expect(root).toHaveAttribute('data-font-ui', 'ibm-plex-sans');
    expect(watch.pageErrors).toEqual([]);
  });
}
