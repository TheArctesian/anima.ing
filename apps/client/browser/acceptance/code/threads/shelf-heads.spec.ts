import { expect, test } from '../../../test-hub';
import { outsideMarked } from '../../../gallery/code-shell/outside';
import { installDesktopShell } from '../../../gallery/threads/desktop-shell';
import { EVERY_STATE, IDS } from '../../../gallery/threads/scenario';

test.use({ signedIn: true, reducedMotion: 'reduce', viewport: { width: 1280, height: 620 } });

const SETTLED = 'Tidy the device page';
const QUIET = Array.from({ length: 12 }, (_, at) => ({
  ...EVERY_STATE.rows.find((row) => row['id'] === IDS.yourTurn),
  id: `0190b000-0000-7000-8000-0000000001${String(at).padStart(2, '0')}`,
  title: `Quiet thread ${String(at + 1)}`,
  last: `@-${String(1400 + at)}`,
}));

test('TH180: the shelf Settled stays in sight under a long list, and opens to its threads', async ({ page, context }, info) => {
  const rows = [...EVERY_STATE.rows, ...QUIET];
  const fixture = outsideMarked({ ...EVERY_STATE, rows }, rows.map((row) => String(row['id'])));
  await installDesktopShell(context, { ...fixture, listings: fixture.listings.map((row) => (row['thread'] === IDS.earlier ? { ...row, settled_at: '@-100' } : row)) });
  await page.goto('/code');
  const inbox = page.getByRole('complementary', { name: 'Threads of this computer' });
  const list = inbox.getByRole('region', { name: 'Threads' });
  const head = inbox.getByRole('button', { name: /^Settled/ });
  await expect(inbox.getByText('Quiet thread 1', { exact: true })).toBeAttached();
  expect(await list.evaluate((node) => node.scrollHeight - node.clientHeight)).toBeGreaterThan(100);
  await expect(head).toBeInViewport({ ratio: 1 });
  await page.screenshot({ path: info.outputPath('folded.png'), scale: 'css' });

  // The last thread of the list is not left under the heads.
  const last = inbox.getByRole('button', { name: /Quiet thread 12/ });
  await last.focus();
  const [row, working] = [await last.boundingBox(), await inbox.getByRole('button', { name: /^Working/ }).boundingBox()];
  expect((row?.y ?? 0) + (row?.height ?? 0)).toBeLessThanOrEqual(working?.y ?? 0);

  await list.evaluate((node) => { node.scrollTop = 0; });
  await head.click();
  const settled = inbox.getByRole('button', { name: new RegExp(SETTLED) });
  await expect(settled).toBeInViewport({ ratio: 1 });
  await settled.click({ trial: true });
  await page.screenshot({ path: info.outputPath('open.png'), scale: 'css' });
});

test('TH180: a list that grows after it opened marks that more is below', async ({ page, context }) => {
  await page.setViewportSize({ width: 1280, height: 1400 });
  await installDesktopShell(context, outsideMarked(EVERY_STATE, EVERY_STATE.rows.map((row) => String(row['id']))));
  await page.goto('/code');
  const list = page.getByRole('region', { name: 'Threads' });
  await expect(list.getByText('Review the sign-in flow', { exact: true })).toBeVisible();
  await expect(list).not.toHaveAttribute('data-more-below');
  await list.getByRole('list', { name: 'Threads' }).evaluate((node) => {
    const late = document.createElement('li');
    late.style.cssText = 'flex: none; block-size: 2000px';
    node.prepend(late);
  });
  await expect(list).toHaveAttribute('data-more-below');
});
