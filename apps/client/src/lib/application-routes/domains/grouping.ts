import type { ApplicationRoute } from '../api';
import type { DnsAccount, DnsDomain } from './api';

/** A domain of a connected account. The provider gives its ID, so only the pair is unique. */
export interface Domain extends DnsDomain {
  readonly key: string;
  readonly account: string;
}

export interface DomainRoutes {
  readonly domain: Domain;
  readonly routes: readonly ApplicationRoute[];
}

export interface Grouped {
  readonly used: readonly DomainRoutes[];
  readonly unused: readonly Domain[];
  /** Routes whose domain is in no connected account. */
  readonly others: readonly ApplicationRoute[];
}

export function domainOf(account: Pick<DnsAccount, 'id'>, domain: DnsDomain): Domain {
  return { ...domain, account: account.id, key: `${account.id}/${domain.id}` };
}

const plain = (name: string): string => name.toLowerCase().replace(/\.$/u, '');

function holds(domain: string, name: string): boolean {
  return name === domain || name.endsWith(`.${domain}`);
}

const active = (domain: Domain): number => (domain.state === 'ACTIVE' ? 1 : 0);

/**
 * The longest domain that holds the name: `a.lab.example.com` belongs to `lab.example.com` before `example.com`.
 * Of two with one name the active one answers.
 */
export function holderOf(name: string, domains: readonly Domain[]): Domain | undefined {
  const wanted = plain(name);
  return domains
    .filter((domain) => holds(plain(domain.name), wanted))
    .toSorted((one, other) => other.name.length - one.name.length || active(other) - active(one))[0];
}

export function grouped(routes: readonly ApplicationRoute[], domains: readonly Domain[]): Grouped {
  const held = new Map<string, ApplicationRoute[]>();
  const others: ApplicationRoute[] = [];
  for (const route of routes) {
    const domain = holderOf(route.name, domains);
    if (domain === undefined) others.push(route);
    else held.set(domain.key, [...(held.get(domain.key) ?? []), route]);
  }
  const sorted = domains.toSorted((a, b) => a.name.localeCompare(b.name));
  return {
    used: sorted.flatMap((domain) => {
      const routes = held.get(domain.key);
      return routes === undefined ? [] : [{ domain, routes }];
    }),
    unused: sorted.filter((domain) => !held.has(domain.key)),
    others,
  };
}

/** The part of the name before its domain; the domain itself has none. */
export function hostOf(name: string, domain: string): string {
  return plain(name) === plain(domain) ? '' : name.slice(0, name.length - domain.length - 1);
}
