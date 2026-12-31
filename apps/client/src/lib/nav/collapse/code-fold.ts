/** On Code and Hosting the bar folds to its icons for the visit; the stored choice stays (OD-THR60). */

/** The specimen `/code-kit` is not the page Code. */
export function foldsBar(pathname: string): boolean {
  return pathname === '/code' || pathname.startsWith('/code/') || pathname === '/hosting' || pathname.startsWith('/hosting/');
}

export interface BarFold {
  readonly stored: boolean;
  readonly openedHere: boolean;
  readonly inHosting?: boolean;
}

export function shownFolded(fold: BarFold, pathname: string): boolean {
  if (!foldsBar(pathname)) return fold.stored;
  return !fold.openedHere || Boolean(fold.inHosting) !== pathname.startsWith('/hosting');
}

/** Folding on Code only ends the visit's opening, since Code folds the bar anyway. */
export function afterToggle(fold: BarFold, next: boolean, pathname: string): { readonly fold: BarFold; readonly store: boolean } {
  if (!foldsBar(pathname)) return { fold: { stored: next, openedHere: false }, store: true };
  // Keep the user's main sidebar choice intact while Hosting has its own navigation.
  if (pathname.startsWith('/hosting')) return { fold: { stored: fold.stored, openedHere: !next, inHosting: true }, store: false };
  if (!next) return { fold: { stored: false, openedHere: true }, store: fold.stored };
  return { fold: { stored: fold.stored, openedHere: false }, store: false };
}

export function afterLeaving(fold: BarFold, pathname: string): BarFold {
  if (!fold.openedHere || (foldsBar(pathname) && !shownFolded(fold, pathname))) return fold;
  return { stored: fold.stored, openedHere: false };
}
