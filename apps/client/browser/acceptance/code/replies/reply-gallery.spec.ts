import { expect, test, type Page } from '@playwright/test';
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

async function openGallery(page: Page) {
  const context = page.context();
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
  return { gallery, images };
}

for (const width of [720, 1440]) {
  for (const theme of ['dark', 'light']) {
    test(`DS-10: navigate and zoom a stored reply gallery at ${String(width)}px in ${theme}`, async ({ page }, info) => {
      await page.setViewportSize({ width, height: 900 });
      await page.emulateMedia({ reducedMotion: theme === 'light' ? 'reduce' : 'no-preference' });
      await page.addInitScript(choice => localStorage.setItem('anima.theme', choice), theme);
      const { gallery, images } = await openGallery(page);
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

for (const width of [720, 1440]) {
  test(`DS-10: recover from a failed gallery preview at ${String(width)}px`, async ({ page }, info) => {
    await page.setViewportSize({ width, height: 900 });
    await page.emulateMedia({ reducedMotion: 'reduce' });
    await page.addInitScript(choice => localStorage.setItem('anima.theme', choice), width === 720 ? 'dark' : 'light');
    const { gallery, images } = await openGallery(page);
    const opener = gallery.getByRole('button', { name: 'Enlarge Harbour' });
    await opener.press('Enter');
    const inspector = page.getByRole('region', { name: 'Image gallery inspector' });
    const viewport = inspector.getByRole('region', { name: 'Enlarged image' });
    const zoom = inspector.getByRole('button', { name: 'Zoom in' });
    await expect(zoom).toBeEnabled();

    // Inline PNGs bypass network routes. Hold the next preview's load event,
    // then let the browser report a decode error on just that image.
    await viewport.evaluate(node => {
      node.addEventListener('load', event => event.stopImmediatePropagation(), { once: true, capture: true });
    });
    const dusk = inspector.getByRole('button', { name: 'Show Dusk' });
    await dusk.press('Enter');
    await expect(dusk).toHaveAttribute('aria-pressed', 'true');
    const pending = viewport.getByRole('img', { name: 'Dusk' });
    await expect(pending).toHaveAttribute('src', images[1].src);
    await expect(viewport).toHaveAttribute('aria-busy', 'true');
    await expect(zoom).toBeDisabled();
    await pending.evaluate(node => node.setAttribute('src', 'data:image/png;base64,AAAA'));
    await expect(viewport).toHaveAttribute('aria-busy', 'false');
    const status = viewport.getByRole('status');
    await expect(status).toHaveText('Image preview unavailable.');
    await expect(status).toBeInViewport({ ratio: 1 });
    await expect(viewport).toContainText('Three colour studies.');
    await expect(viewport.getByRole('img')).toHaveCount(0);
    await expect(zoom).toBeDisabled();
    await expect(dusk).toBeFocused();
    await page.screenshot({ path: info.outputPath('unavailable.png') });

    await dusk.press('ArrowRight');
    await page.keyboard.press('Enter');
    await expect(viewport.getByRole('img', { name: 'Forest' })).toHaveAttribute('src', images[2].src);
    await expect(zoom).toBeEnabled();
    await expect(viewport).toHaveAttribute('aria-busy', 'false');
    await expect(status).toBeEmpty();
    await expect(viewport).not.toContainText('Three colour studies.');
    await page.screenshot({ path: info.outputPath('recovered.png') });
    await page.keyboard.press('Escape');
    await expect(opener).toBeFocused();
  });
}
