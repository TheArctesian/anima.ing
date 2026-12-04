import { webUrlFrom } from '$lib/web-interfaces/shell/events';

const WEB_ADDRESS = /^https?:\/\//iu;
const HIDDEN = /[\p{White_Space}\p{Cc}\p{Cf}\\]/u;

/** The address is explicit Markdown from an untrusted session. */
export function linkAddress(text: string): string | null {
  if (!WEB_ADDRESS.test(text) || HIDDEN.test(text)) return null;
  const checked = webUrlFrom(text);
  if (checked === null) return null;
  const address = new URL(checked);
  return address.hostname !== '' && address.username === '' && address.password === '' ? address.href : null;
}
