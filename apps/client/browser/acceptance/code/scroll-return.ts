import { expect, type Locator } from '@playwright/test';

/** The whole scrollport must be readable up to its last visible line. */
export async function expectClearReturn(scroller: Locator, button: Locator, touch: boolean): Promise<void> {
  await expect(button).toBeInViewport({ ratio: 1 });
  await expect.poll(async () => {
    const lane = await scroller.boundingBox();
    const pill = await button.boundingBox();
    if (!lane || !pill || lane.height <= 0) return false;
    return pill.y >= lane.y + lane.height && Math.abs(pill.x + pill.width / 2 - lane.x - lane.width / 2) <= 1;
  }).toBe(true);
  if (touch) expect((await button.boundingBox())?.height).toBeGreaterThanOrEqual(44);
}

/** Once the pill leaves, the last line must stay at the end as the scrollport regains the space. */
export async function expectRestoredEnd(scroller: Locator, touch: boolean): Promise<void> {
  if (!touch) await expect(scroller).toBeFocused();
  await expect.poll(() => scroller.evaluate(async (node) => {
    const gap = (): number => Math.abs(node.scrollHeight - node.scrollTop - node.clientHeight);
    const height = node.clientHeight;
    const first = gap();
    await new Promise<void>((done) => requestAnimationFrame(() => requestAnimationFrame(() => done())));
    return Math.max(first, gap(), Math.abs(node.clientHeight - height));
  })).toBeLessThanOrEqual(1);
}
