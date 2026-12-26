import { expect, test } from '@playwright/test';
import { scenario, select } from '../../../gallery/code-shell/replies/reply-fixture';
import { installDesktopShell } from '../../../gallery/threads/desktop-shell';
import { HUB_ORIGIN } from '../../../synthetic/access';
import { installSyntheticHub } from '../../../synthetic/synthetic-hub';

function samples() {
  const canvas = document.createElement('canvas');
  canvas.width = 320;
  canvas.height = 200;
  const paint = canvas.getContext('2d');
  if (!paint) throw new Error('Canvas unavailable');
  const sample = (alt: string, colour: string) => {
    paint.fillStyle = colour;
    paint.fillRect(0, 0, canvas.width, canvas.height);
    paint.fillStyle = 'white';
    paint.font = '26px sans-serif';
    paint.fillText(alt, 28, 110);
    return { alt, src: canvas.toDataURL() };
  };
  return [sample('Harbour', 'midnightblue'), sample('Dusk', 'maroon'), sample('Forest', 'darkslategrey')] as const;
}

for (const width of [720, 1440]) {
  for (const theme of ['dark', 'light']) {
    test(`DS-10: navigate and zoom a stored reply gallery at ${String(width)}px in ${theme}`, async ({ page, context }, info) => {
      await page.setViewportSize({ width, height: 900 });
      await page.emulateMedia({ reducedMotion: theme === 'light' ? 'reduce' : 'no-preference' });
      await page.addInitScript(choice => localStorage.setItem('anima.theme', choice), theme);
      const images = await page.evaluate(samples);
      const fixture = scenario();
      const reply = Object.values(fixture.threads)[0]?.entries.find(entry => entry.kind === 'reply');
      if (!reply) throw new Error('Missing stored reply');
      const fence = '```';
      reply.text = [fence + 'anima-gallery-v1', JSON.stringify({ images, fallback: 'Three colour studies.' }), fence].join('\n');
      await installDesktopShell(context, fixture);
      await (await installSyntheticHub(context)).signIn();
      await page.goto(`${HUB_ORIGIN}/code`);
      await select(page, /Stored comparison/);

      const gallery = page.getByRole('figure', { name: 'Image gallery' });
      const first = gallery.getByRole('button', { name: 'Enlarge Harbour' });
      const last = gallery.getByRole('button', { name: 'Enlarge Forest' });
      await expect(gallery).toContainText('Three colour studies.');
      await first.press('ArrowLeft');
      await expect(last).toBeFocused();
      await page.keyboard.press('Enter');
      const inspector = page.getByRole('region', { name: 'Image gallery inspector' });
      await expect(inspector.getByRole('heading')).toBeFocused();
      await expect(inspector.getByRole('button', { name: 'Add image to draft' })).toHaveCount(0);
      const strip = inspector.getByRole('toolbar', { name: 'Image thumbnails' });
      const forest = strip.getByRole('button', { name: 'Show Forest' });
      const harbour = strip.getByRole('button', { name: 'Show Harbour' });
      const viewport = inspector.getByRole('region', { name: 'Enlarged image' });
      const preview = viewport.getByRole('img');
      await expect(preview).toHaveAttribute('src', images[2].src);
      await forest.press('ArrowRight');
      await expect(harbour).toBeFocused();
      await expect(forest).toHaveAttribute('aria-pressed', 'true');
      await page.keyboard.press('Enter');
      await expect(harbour).toHaveAttribute('aria-pressed', 'true');
      await expect(forest).toHaveAttribute('aria-pressed', 'false');
      await expect(preview).toHaveAttribute('src', images[0].src);
      const zoom = inspector.getByRole('button', { name: 'Zoom in' });
      await expect(zoom).toBeEnabled();
      const fits = () => viewport.evaluate(node => node.scrollWidth <= node.clientWidth && node.scrollHeight <= node.clientHeight);
      await expect.poll(fits).toBe(true);
      await page.screenshot({ path: info.outputPath('gallery.png') });
      const overflow = () => viewport.evaluate(node => node.scrollWidth > node.clientWidth);
      await zoom.press('Enter');
      await expect.poll(overflow).toBe(true);
      await inspector.getByRole('button', { name: 'Fit image' }).press('Enter');
      await expect.poll(fits).toBe(true);
      await page.keyboard.press('Escape');
      await expect(inspector).toHaveCount(0);
      await expect(last).toBeFocused();
      await page.keyboard.press('Home');
      await expect(first).toBeFocused();
      await page.keyboard.press('Enter');
      await expect(harbour).toHaveAttribute('aria-pressed', 'true');
      await inspector.getByRole('button', { name: 'Close gallery' }).press('Enter');
      await expect(inspector).toHaveCount(0);
      await expect(first).toBeFocused();
    });
  }
}
