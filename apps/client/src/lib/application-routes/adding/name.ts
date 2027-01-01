export interface NameParts {
  readonly host: string;
  /** Empty: the person types the whole name. */
  readonly domain: string;
}

const plain = (name: string): string => name.trim().toLowerCase().replace(/\.$/u, '');

/** The parts of a name at the longest of the domains that holds it. */
export function partsOf(name: string, domains: readonly string[]): NameParts {
  const whole = plain(name);
  const domain = domains.filter((each) => whole === each || whole.endsWith(`.${each}`)).toSorted((a, b) => b.length - a.length)[0];
  if (domain === undefined) return { host: name, domain: '' };
  return { host: whole === domain ? '' : whole.slice(0, -domain.length - 1), domain };
}

/** A whole name typed in the field of the host stays that name. */
export function fullName({ host, domain }: NameParts): string {
  if (domain === '') return host;
  const typed = plain(host);
  if (typed === '') return domain;
  return typed === domain || typed.endsWith(`.${domain}`) ? typed : `${typed}.${domain}`;
}
