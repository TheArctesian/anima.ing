import type { Locator, Page } from '@playwright/test';
import { expect, test } from '../../test-hub';
import { expectPhoneFrame, IPHONE } from '../../gallery/code-phone/phone-frame';
import { onOperations } from '../../gallery/steps';
import { installDesktopShell } from '../../gallery/threads/desktop-shell';
import { BEARER_TOKEN, HUB_ORIGIN } from '../../synthetic/access';
import { installSyntheticHub } from '../../synthetic/synthetic-hub';

const book = {
  id: 'copy-one', workId: 'work', editionId: 'edition', revision: 1, title: 'Sea Glass', author: 'J. Dale',
  written: 1970, firstPublished: 1974, editionYear: 2010, approximate: false, origin: '', synopsis: '', notes: '',
  format: 'physical', spot: 'B', placeId: 'study', ownership: 'owned', status: 'finished',
};
const region = { batchId: 'scan-one', copyId: book.id, ordinal: 3 };
const original = [400, 100, 600, 900];
const refusal = 'The shelf is busy. Try again.';

test.use({
  hub: async ({ context }, use) => {
    // GraphQL accepts browser sign-in, but the attachment transfer needs the synthetic shell's key store.
    await installDesktopShell(context, { rows: [], threads: {}, running: [], listings: [], updates: [] });
    const hub = await installSyntheticHub(context, { fixtures: loaded => ({ ...loaded, extensionsOn: ['library'] }) });
    await hub.signIn();
    await use(hub);
  },
});

// Generate a JPEG with five spines. The stored bounds correspond to the middle volume.
async function shelfImage(page: Page) {
  const data = await page.evaluate(() => {
    const canvas = document.createElement('canvas');
    canvas.width = 600;
    canvas.height = 200;
    const pen = canvas.getContext('2d');
    if (!pen) throw new Error('Cannot draw synthetic shelf');
    pen.fillStyle = 'saddlebrown';
    pen.fillRect(0, 0, 600, 200);
    ['slategray', 'darkslateblue', 'teal', 'maroon', 'midnightblue'].forEach((color, i) => {
      pen.fillStyle = color;
      pen.fillRect(i * 120, 20, 120, 160);
      pen.fillStyle = 'wheat';
      for (const top of [34, 164]) pen.fillRect(i * 120 + 6, top, 108, 2);
      pen.font = '18px serif';
      pen.textAlign = 'center';
      pen.fillText(i === 2 ? 'Sea Glass' : String(i + 1), i * 120 + 60, 106);
    });
    return canvas.toDataURL('image/jpeg');
  });
  expect(data).toMatch(/^data:image\/jpeg;base64,/);
  return Buffer.from(data.slice(data.indexOf(',') + 1), 'base64');
}

async function installShelf(page: Page, moved: boolean) {
  // WebKit routes the local preview through the synthetic hub unless the browser handles its own blob URL.
  await page.route(url => url.protocol === 'blob:' && url.origin === HUB_ORIGIN, route => route.continue());
  const body = await shelfImage(page);
  const photo = { id: '146bbd43-d045-4a0f-a928-73afcd59fd10', name: 'shelf.jpg', key: 'library', mediaType: 'image/jpeg', size: body.length };
  const scan = { ...region, bounds: original, captured: '2026-11-24T12:00:00Z', placeId: moved ? 'attic' : book.placeId };
  const reads: string[] = [];
  const saves: unknown[] = [];
  await onOperations(page, ['LibraryList'], route => route.fulfill({ json: { data: { libraryBooks: [book] } } }));
  await onOperations(page, ['LibraryPlaces'], route => route.fulfill({ json: { data: { places: [{ id: 'study', title: 'Study' }] } } }));
  await onOperations(page, ['LibraryNotes'], route => route.fulfill({ json: { data: { libraryNotes: [] } } }));
  await onOperations(page, ['LibraryRegions'], route => {
    const { variables } = route.request().postDataJSON() as { variables: { copyId: string } };
    return route.fulfill({ json: { data: { libraryRegions: variables.copyId === book.id ? [scan] : [] } } });
  });
  await onOperations(page, ['LibraryCoverFiles'], route => {
    const { variables } = route.request().postDataJSON() as { variables: { owner: string } };
    const attachments = variables.owner === 'library_scan:' + scan.batchId ? [{ ...photo, key: 'other', id: 'wrong-key' }, photo] : [];
    return route.fulfill({ json: { data: { attachments } } });
  });
  await page.route(HUB_ORIGIN + '/files/v1/attachments/**', async route => {
    const request = route.request();
    reads.push(request.method() + ' ' + new URL(request.url()).pathname);
    const authorized = (await request.headerValue('authorization')) === 'Bearer ' + BEARER_TOKEN;
    if (!authorized) return route.fulfill({ status: 401 });
    return route.fulfill({ contentType: photo.mediaType, body });
  });
  await onOperations(page, ['LibraryCorrect'], route => {
    const { variables } = route.request().postDataJSON() as { variables: { input: unknown } };
    saves.push(variables.input);
    if (saves.length === 1) return route.fulfill({ json: { errors: [{ message: refusal }] } });
    return route.fulfill({ json: { data: { correctLibraryRegion: 'saved' } } });
  });
  return { reads, saves, expected: 'GET /files/v1/attachments/' + photo.id };
}

async function activate(control: Locator, phone: boolean) {
  if (phone) await control.tap();
  else await control.press('Enter');
}

async function capture(target: Locator, name: string, image: Locator = target) {
  const page = target.page();
  // Keep the entire photograph in view with the sliders and the save result.
  await image.evaluate(node => {
    const heading = node.closest('details')?.querySelector('summary');
    (heading ?? node).scrollIntoView({ block: 'start', behavior: 'instant' });
  });
  await target.evaluate(node => node.scrollIntoView({ block: 'nearest', behavior: 'instant' }));
  await expect(image).toBeInViewport({ ratio: 1 });
  await expect(target).toBeInViewport({ ratio: 1 });
  await expect.poll(() => target.evaluate(node => {
    const box = node.getBoundingClientRect();
    return [0.1, 0.9].every(y => node.contains(document.elementFromPoint(box.left + box.width / 2, box.top + box.height * y)));
  })).toBe(true);
  await page.screenshot({ path: test.info().outputPath(name + '.png'), scale: 'css', animations: 'disabled' });
}

async function expectBounds(dialog: Locator, bounds: number[]) {
  const overlay = dialog.locator('.photograph .region');
  await expect(overlay).toHaveCSS('pointer-events', 'none');
  await expect(overlay).toHaveCSS('outline-style', 'solid');
  await expect(overlay).toHaveCSS('background-image', 'none');
  // Resolve the computed colour in the browser regardless of its CSS colour syntax.
  expect(await overlay.evaluate(node => {
    const style = getComputedStyle(node);
    const pixel = document.createElement('canvas').getContext('2d');
    if (!pixel) throw new Error('Cannot sample shelf highlight');
    pixel.fillStyle = style.backgroundColor;
    pixel.fillRect(0, 0, 1, 1);
    return { transparent: pixel.getImageData(0, 0, 1, 1).data[3] === 0, outlined: parseFloat(style.outlineWidth) > 0 };
  })).toEqual({ transparent: true, outlined: true });
  await expect.poll(() => dialog.locator('.photograph').evaluate(node => {
    const image = node.querySelector('img')?.getBoundingClientRect();
    const box = node.querySelector('.region')?.getBoundingClientRect();
    if (!image || !box || !image.height) return [];
    return [(box.left - image.left) / image.width, (box.top - image.top) / image.height,
      (box.right - image.left) / image.width, (box.bottom - image.top) / image.height].map(value => Math.round(value * 1000));
  })).toEqual(bounds);
}

async function adjust(dialog: Locator, phone: boolean, saves: unknown[]) {
  await activate(dialog.getByText('Adjust spine boundary', { exact: true }), phone);
  const left = dialog.getByRole('slider', { name: 'Left' });
  const reset = dialog.getByRole('button', { name: 'Reset', exact: true });
  const save = dialog.getByRole('button', { name: 'Save position' });
  const status = dialog.locator('details details').getByRole('status');
  await left.press('End');
  await expect(left).toHaveValue('1000');
  await expect(save).toBeDisabled();
  expect(saves).toEqual([]);
  await activate(reset, phone);
  await expect(left).toHaveValue('400');
  await expectBounds(dialog, original);
  await left.press('Home');
  const bounds = [0, 100, 600, 900];
  await expectBounds(dialog, bounds);
  await expect(save).toBeEnabled();
  await activate(save, phone);
  await expect(status).toHaveText(refusal);
  const input = { ...region, bounds, previous: original };
  expect(saves).toEqual([input]);
  await expect(left).toHaveValue('0');
  const image = dialog.getByRole('img', { name: 'Shelf at the time of scanning' });
  if (!phone) {
    const tab = test.info().project.name === 'webkit' && process.platform === 'darwin' ? 'Alt+Tab' : 'Tab';
    await dialog.getByRole('slider', { name: 'Bottom' }).press(tab);
    await expect(save).toBeFocused();
    await expect.poll(() => save.evaluate(node => {
      const style = getComputedStyle(node);
      return node.matches(':focus-visible') && style.outlineStyle !== 'none' && parseFloat(style.outlineWidth) > 0;
    })).toBe(true);
  }
  await capture(status, 'refused', image);
  await activate(save, phone);
  await expect(status).toHaveText('Position saved.');
  expect(saves).toEqual([input, input]);
  await left.press('ArrowRight');
  await expect(left).toHaveValue('1');
  await activate(reset, phone);
  await expect(left).toHaveValue('0');
  await expectBounds(dialog, bounds);
  expect(saves).toHaveLength(2);
  await capture(status, 'saved', image);
}

for (const width of [390, 1280]) {
  const phone = width === 390;
  for (const theme of ['light', 'dark'] as const) {
    test.describe('Shelf photo at ' + width + 'px in ' + theme, () => {
      test.use({ viewport: { width, height: 844 }, hasTouch: phone, ...(phone ? { userAgent: IPHONE } : {}),
        colorScheme: theme, reducedMotion: theme === 'light' ? 'reduce' : 'no-preference' });

      test('DS-11: reset crossed spine bounds and retry a refused position without losing edits', async ({ page, watch, hub }) => {
        const moved = theme === 'dark';
        const { reads, saves, expected } = await installShelf(page, moved);
        await page.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
        await page.goto('/library');
        await expect(page.locator('html')).toHaveAttribute('data-theme', theme);
        if (phone) await expectPhoneFrame(page);
        await activate(page.getByRole('button', { name: /Sea Glass/ }), phone);
        const dialog = page.getByRole('dialog', { name: 'Library' });
        await expect(dialog.getByRole('heading', { name: book.title })).toBeVisible();
        await expect.poll(() => reads).toEqual([expected]);
        await activate(dialog.locator('summary').filter({ hasText: moved ? /^Previous shelf/ : /^Find on shelf/ }), phone);
        const image = dialog.getByRole('img', { name: 'Shelf at the time of scanning' });
        await expect.poll(() => image.evaluate(node => (node as HTMLImageElement).naturalWidth)).toBe(600);
        expect(reads).toEqual([expected]);
        await page.evaluate(() => document.fonts.ready);
        await expectBounds(dialog, original);
        await capture(image, 'spine');
        await adjust(dialog, phone, saves);
        await activate(dialog.getByRole('button', { name: 'Close', exact: true }), phone);
        await expect(dialog).toBeHidden();
        expect(hub.recording.foreignRequests).toBe(0);
        expect(watch.pageErrors).toEqual([]);
      });
    });
  }
}
