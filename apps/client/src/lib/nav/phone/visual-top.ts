export type VisibleArea = Pick<VisualViewport, 'offsetTop' | 'height' | 'width' | 'addEventListener' | 'removeEventListener'>;

/** The window behind the visible area: how tall it is, and its scroll, which iOS moves while the keyboard is open. */
export type Page = Pick<Window, 'scrollY' | 'scrollTo' | 'addEventListener' | 'removeEventListener'>;

/**
 * The keyboard is open when it takes more than a fifth of the tallest visible area of this width: the bar of words of iOS
 * alone takes less. The web view of iOS makes the window as short as the visible area, so the window is no measure (M2-9).
 */
export function keyboardOpen(visibleHeight: number, tallest: number): boolean {
  return visibleHeight < tallest * 0.8;
}

/**
 * iOS moves the visible area when the keyboard opens and a fixed element stays behind, so `bar.css` follows this (MOB-011).
 * While the keyboard is open the root has `data-keyboard`, so the bar of the phone steps aside; when it closes, the page
 * goes back to the scroll it had when the field took the focus, before iOS moved it, which iOS does not always do (M2-9).
 */
export function followVisualTop(root: HTMLElement, area: VisibleArea | null | undefined, page?: Page): () => void {
  if (area == null) return () => undefined;
  /** The scroll when a field took the focus with the keyboard closed; `restore` is set once the keyboard opened. */
  let before = 0;
  let restore = false;
  let open = false;
  /** The tallest visible area at the current width; a turn of the phone starts it again. */
  let tallest = { width: area.width, height: area.height };
  const focused = (): void => {
    if (page !== undefined && !open) before = page.scrollY;
  };
  const update = (): void => {
    root.style.setProperty('--visual-block-start', `${String(Math.max(0, area.offsetTop))}px`);
    root.style.setProperty('--visual-block-size', `${String(area.height)}px`);
    // The Android plugin owns data-keyboard once it has reported the system bars.
    // A split-screen resize can look like an IME opening, or reset the tallest height mid-entry.
    if (page === undefined || root.style.getPropertyValue('--android-bottom') !== '') return;
    if (area.width !== tallest.width) tallest = { width: area.width, height: area.height };
    else if (area.height > tallest.height) tallest = { ...tallest, height: area.height };
    open = keyboardOpen(area.height, tallest.height);
    if (open) restore = true;
    else if (restore) {
      page.scrollTo(0, before);
      restore = false;
    }
    if (open) root.dataset['keyboard'] = '';
    else delete root.dataset['keyboard'];
  };
  update();
  area.addEventListener('resize', update);
  area.addEventListener('scroll', update);
  page?.addEventListener('focusin', focused);
  return () => {
    area.removeEventListener('resize', update);
    area.removeEventListener('scroll', update);
    page?.removeEventListener('focusin', focused);
  };
}
