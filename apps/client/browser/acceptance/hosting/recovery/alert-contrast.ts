import type { Locator } from '@playwright/test';
import { expect } from '../../../test-hub';

/** Both recovery alerts use solid text on a stack of plain surface fills. */
export async function checkAlertContrast(alert: Locator) {
  const ratio = await alert.evaluate(node => {
    const ctx = document.createElement('canvas').getContext('2d');
    if (!ctx) throw new Error('Canvas unavailable for alert contrast check');
    const paint = (color: string) => {
      ctx.fillStyle = color;
      ctx.fillRect(0, 0, 1, 1);
      const [r, g, b] = Array.from(ctx.getImageData(0, 0, 1, 1).data, byte => {
        const c = byte / 255;
        return c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4;
      });
      if (r === undefined || g === undefined || b === undefined) throw new Error('Missing alert contrast channels');
      return 0.2126 * r + 0.7152 * g + 0.0722 * b + 0.05;
    };
    const layers: string[] = [];
    for (let el: Element | null = node; el; el = el.parentElement) layers.push(getComputedStyle(el).backgroundColor);
    let bg = paint('white');
    for (const color of layers.reverse()) bg = paint(color);
    const fg = paint(getComputedStyle(node).color);
    return Math.max(bg, fg) / Math.min(bg, fg);
  });
  expect(ratio).toBeGreaterThanOrEqual(4.5);
}
