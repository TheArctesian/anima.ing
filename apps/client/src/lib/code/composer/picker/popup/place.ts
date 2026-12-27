import { menuPlace } from '../../../kit/menu';

export function placePicker(element: HTMLElement, trigger: HTMLElement, align: 'start' | 'end', chatOnly: boolean): void {
  if (chatOnly && matchMedia('(width < 40rem)').matches) {
    element.style.maxBlockSize = '';
    element.style.insetInlineStart = '';
    element.style.insetInlineEnd = '';
    element.style.insetBlockStart = '';
    return;
  }
  const anchor = trigger.getBoundingClientRect();
  const gap = Number.parseFloat(getComputedStyle(element).marginBlockEnd) || 0;
  const spot = menuPlace(
    anchor,
    { width: element.offsetWidth, height: element.offsetHeight },
    { width: document.documentElement.clientWidth, height: document.documentElement.clientHeight },
    { side: 'above', align, gap },
  );
  /* In Chat the width follows the lit row, so the popup holds on to the edge that meets its trigger. */
  if (chatOnly && align === 'end') element.style.insetInlineEnd = `${String(document.documentElement.clientWidth - spot.left - element.offsetWidth)}px`;
  else element.style.insetInlineStart = `${String(spot.left)}px`;
  if (chatOnly) placeChatPicker(element, anchor, gap);
  else element.style.insetBlockStart = `max(var(--code-composer-picker-titlebar), ${String(spot.top)}px)`;
}

/** The empty Chat composer can sit near the middle of a window. Prefer above, but keep the chip
 * available for dismissal and scroll the model list on the roomier side in short windows. */
function placeChatPicker(panel: HTMLElement, anchor: DOMRect, gap: number): void {
  panel.style.maxBlockSize = '';
  panel.style.insetBlockStart = 'var(--code-composer-picker-titlebar)';
  const strip = Number.parseFloat(getComputedStyle(panel).insetBlockStart);
  const above = anchor.top - gap - strip;
  const below = document.documentElement.clientHeight - anchor.bottom - gap * 2;
  const height = panel.offsetHeight;
  const up = height <= above || above >= below;
  panel.style.maxBlockSize = String(up ? above : below) + 'px';
  panel.style.insetBlockStart = String(up ? strip + Math.max(0, above - height) : anchor.bottom + gap) + 'px';
}
