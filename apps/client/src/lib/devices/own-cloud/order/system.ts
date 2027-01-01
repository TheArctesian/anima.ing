import type { IconName } from '$lib/icons/icons';

/** The mark of a stock image, or of Linux for a template of the person. */
export function markOf(name: string): IconName {
  if (/ubuntu/i.test(name)) return 'simple-icons:ubuntu';
  return /debian/i.test(name) ? 'simple-icons:debian' : 'simple-icons:linux';
}

/** The name with no words that are the same for each image. */
export const shortName = (name: string): string => name.replace(/\s*(?:\(LTS\)|\bLTS\b|\bx64\b|\bamd64\b)/gi, '').trim() || name;
