import type { Locator } from '@playwright/test';
import { expect } from '../../../test-hub';

/** Send a synthetic paste without touching the system clipboard or logging its contents. */
export async function pasteText(field: Locator, text: string): Promise<void> {
  const result = await field.evaluate((node, sample) => {
    const clipboardData = new DataTransfer();
    clipboardData.setData('text/plain', sample);
    const event = new ClipboardEvent('paste', { clipboardData, bubbles: true, cancelable: true });
    // Firefox creates an empty transfer instead of using the one passed to the constructor.
    if (event.clipboardData !== clipboardData && !event.clipboardData?.getData('text/plain')) {
      Object.defineProperty(event, 'clipboardData', { value: clipboardData });
    }
    const intact = event.clipboardData?.getData('text') === sample;
    node.dispatchEvent(event);
    return { intact, handled: event.defaultPrevented };
  }, text);
  expect(result).toEqual({ intact: true, handled: true });
}
