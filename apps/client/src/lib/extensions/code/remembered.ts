// The last answer of each hub about Code, so the bar does not change while the app starts (EXT-023).
const key = (origin: string) => `anima.extensions.code.${origin}`;

/** On, unless the hub at `origin` said off. */
export function codeWasOn(origin: string | undefined): boolean {
  try {
    return origin === undefined || localStorage.getItem(key(origin)) !== 'off';
  } catch {
    return true;
  }
}

export function rememberCode(origin: string | undefined, on: boolean): void {
  if (origin === undefined) return;
  try {
    localStorage.setItem(key(origin), on ? 'on' : 'off');
  } catch {
    // The next start shows Code until the hub answers.
  }
}
