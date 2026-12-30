/** In characters; a longer link hides its end from the operator. */
export const LINK_MAX = 2048;

export type LinkRefusal = 'scheme' | 'credentials' | 'too-long';

export type LinkCheck = { readonly ok: true; readonly address: string } | { readonly ok: false; readonly reason: LinkRefusal };

export const LINK_REFUSED = 'Blocked a link from the device';

/** One fixed sentence per reason; none holds the link's own text (LOG-007). */
const REFUSAL_TEXT: Readonly<Record<LinkRefusal, string>> = {
  scheme: 'It is not http or https.',
  credentials: 'It holds a user name or password.',
  'too-long': 'It is too long to check.',
};

export function linkRefusalText(reason: LinkRefusal): string {
  return REFUSAL_TEXT[reason];
}

/**
 * K4 §8.7. A user name or password lets a link show a false host; the parsed form, length-checked too, is what the
 * confirmation shows and the browser opens.
 */
export function checkLink(raw: string): LinkCheck {
  if (raw.length > LINK_MAX) return { ok: false, reason: 'too-long' };
  if (!URL.canParse(raw)) return { ok: false, reason: 'scheme' };
  const url = new URL(raw);
  if (url.protocol !== 'http:' && url.protocol !== 'https:') return { ok: false, reason: 'scheme' };
  if (url.username !== '' || url.password !== '') return { ok: false, reason: 'credentials' };
  return url.href.length > LINK_MAX ? { ok: false, reason: 'too-long' } : { ok: true, address: url.href };
}

export function linkTarget(raw: string): string | undefined {
  const check = checkLink(raw);
  return check.ok ? check.address : undefined;
}

/** Plain `window.open`: the desktop shell may route it to the system browser. */
export function openLink(url: string): void {
  window.open(url, '_blank', 'noopener,noreferrer');
}
