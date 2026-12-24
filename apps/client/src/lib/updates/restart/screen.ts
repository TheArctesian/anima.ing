import { isSignedOut, routePath } from '$lib/access/routes';

/** The screen that was open before a restart for an update, so the new start opens it again (UPD-003). */
const KEY = 'anima.update.screen';

/** A saved screen older than this is from a restart that did not occur; it is not opened. */
export const SCREEN_KEPT_MS = 10 * 60 * 1000;

const MOST = 2048;
const BASE = 'http://screen.invalid';

/** Only a path of this client, never an address of a different origin. */
function pathOf(text: string): string | null {
  if (text.length > MOST || !text.startsWith('/') || !URL.canParse(text, BASE)) return null;
  const url = new URL(text, BASE);
  if (url.origin !== BASE || url.pathname.startsWith('//') || isSignedOut(routePath(url.pathname, ''))) return null;
  return `${url.pathname}${url.search}${url.hash}`;
}

/** Keeps the path of `url`. A store that refuses it only means the start opens its first screen. */
export function rememberScreen(storage: Storage, url: URL, now: number): void {
  const path = pathOf(`${url.pathname}${url.search}${url.hash}`);
  if (path === null) return;
  try {
    storage.setItem(KEY, JSON.stringify({ path, at: now }));
  } catch {
    // A full or closed store: the restart still occurs, on the first screen.
  }
}

export function forgetScreen(storage: Storage): void {
  storage.removeItem(KEY);
}

/** Takes the saved screen once: the path, or `null` when none is saved, it is too old, or it is not a path here. */
export function screenToReopen(storage: Storage, now: number): string | null {
  const text = storage.getItem(KEY);
  if (text === null) return null;
  storage.removeItem(KEY);
  let saved: unknown;
  try {
    saved = JSON.parse(text);
  } catch {
    return null;
  }
  if (typeof saved !== 'object' || saved === null || !('path' in saved) || !('at' in saved)) return null;
  const { path, at } = saved;
  if (typeof path !== 'string' || typeof at !== 'number' || now < at || now - at > SCREEN_KEPT_MS) return null;
  return pathOf(path);
}
