import { expect, test, type Page } from '@playwright/test';
import { installDesktopShell } from '../../gallery/threads/desktop-shell';
import { EVERY_STATE } from '../../gallery/threads/scenario';
import { HUB_ORIGIN } from '../../synthetic/access';
import { installSyntheticHub } from '../../synthetic/synthetic-hub';

interface Frame { readonly at: number; readonly card: number; readonly bubble: number | null; readonly beyond: number; readonly answer: number; readonly foot: number | null; readonly streaming: boolean; readonly chars: number }

const REPLY = Array.from({ length: 9 }, (_, at) => `Paragraph ${String(at + 1)} of the reply says a little more about the question, in words that come one after the other so that the thread grows line by line.`).join('\n\n');

/** Runs in the page: the places of the parts that move, on each frame. */
function watch(): void {
  const frames: Frame[] = [];
  Reflect.set(window, '__frames', frames);
  const top = (found: Element | null | undefined): number | null => found?.getBoundingClientRect().top ?? null;
  const step = (): void => {
    const chat = document.querySelector('section[aria-label=Conversation]');
    const lane = chat?.querySelector('.scroller');
    const last = [...(chat?.querySelectorAll('.exchange') ?? [])].at(-1);
    if (chat && lane) frames.push({
      at: performance.now(), card: top(chat.querySelector('.card')) ?? 0, bubble: top(last?.querySelector('.bubble')),
      beyond: lane.scrollHeight - lane.scrollTop - lane.clientHeight, answer: lane.scrollHeight, foot: top(last?.querySelector('.foot')),
      streaming: last?.querySelector('.foot > [role=status]') instanceof Element, chars: last?.querySelector('.prose')?.textContent.length ?? 0,
    });
    requestAnimationFrame(step);
  };
  requestAnimationFrame(step);
}

async function open(page: Page, pace: number): Promise<void> {
  const context = page.context();
  await installDesktopShell(context, { ...EVERY_STATE, plainChat: { model: 'local-model', prompt: 'Hi', reply: REPLY, pace } });
  await (await installSyntheticHub(context)).signIn();
  await page.goto(`${HUB_ORIGIN}/code`);
  await page.getByRole('button', { name: 'Chat mode', exact: true }).click();
  await page.getByRole('button', { name: 'Model, local-model' }).waitFor();
  await page.getByRole('textbox', { name: 'Message' }).fill('Hi');
  await page.waitForTimeout(600);
  await page.evaluate(watch);
}

const frames = (page: Page): Promise<Frame[]> => page.evaluate(() => Reflect.get(window, '__frames') as Frame[]);

/** The frames that show the card on its way. A slow machine draws few of a glide; a jump has none on any machine. */
const onTheWay = (seen: Frame[], start: number, end: number): Frame[] => seen.filter(({ card }) => card > start + 8 && card < end - 8);

test('the first send glides, the thread stays at its end and the finish moves nothing', async ({ page }) => {
  await open(page, 12);
  const start = (await page.locator('.chat .card').boundingBox())?.y ?? 0;
  await page.keyboard.press('Enter');
  await page.getByRole('button', { name: 'Copy reply' }).waitFor();
  await page.waitForTimeout(700);
  const seen = await frames(page);
  if (process.env['MOTION_LOG']) (await import('node:fs')).writeFileSync(process.env['MOTION_LOG'], JSON.stringify(seen));
  const end = seen.at(-1)?.card ?? 0;
  expect(end - start).toBeGreaterThan(80);
  expect(onTheWay(seen, start, end).length).toBeGreaterThan(0);
  expect(Math.max(...seen.filter(({ streaming }) => streaming).map(({ beyond }) => beyond))).toBeLessThanOrEqual(2);
  const last = seen.findLastIndex(({ streaming }) => streaming);
  const finished = seen.slice(last + 1);
  expect(finished.length).toBeGreaterThan(0);
  expect(Math.max(...finished.map(({ answer }) => Math.abs(answer - (seen[last]?.answer ?? 0))))).toBeLessThanOrEqual(30);
  // Details that open at the end of the thread come into view.
  await page.locator('.chat details summary').click();
  await expect.poll(async () => (await frames(page)).at(-1)?.beyond).toBeLessThanOrEqual(1);
  await expect(page.getByText(/output tokens/)).toBeInViewport({ ratio: 1 });
  await expect(page.locator('.chat form.composer')).not.toHaveAttribute('style', /translate/);
});

test('reduced motion sends without a glide', async ({ page }) => {
  await page.emulateMedia({ reducedMotion: 'reduce' });
  await open(page, 2);
  const start = (await page.locator('.chat .card').boundingBox())?.y ?? 0;
  await page.keyboard.press('Enter');
  await page.getByRole('button', { name: 'Copy reply' }).waitFor();
  const seen = await frames(page);
  const end = seen.at(-1)?.card ?? 0;
  expect(end - start).toBeGreaterThan(80);
  expect(onTheWay(seen, start, end)).toEqual([]);
  const places = new Set(seen.map(({ card }) => Math.round(card)));
  expect(places.size).toBeLessThanOrEqual(3);
});
