import type { Account, FoundServer, Options, Server } from './api';

/** A type that one place can make now, with its price there. */
export interface Size {
  readonly id: string;
  readonly words: string;
  readonly memoryMb: number;
  readonly hourly: number | null;
  readonly monthly: number | null;
}

function capacity(cores: number, memoryMb: number, diskGb: number): string {
  const memory = memoryMb >= 1024 ? `${String(Math.round(memoryMb / 102.4) / 10)} GB` : `${String(memoryMb)} MB`;
  return `${String(cores)} CPU, ${memory} memory${diskGb === 0 ? '' : `, ${String(diskGb)} GB disk`}`;
}

/** The types of a place, the cheapest first; one with no known price is last, the smallest of them first. */
export function sizesIn(options: Options, place: string): readonly Size[] {
  const sizes = options.types.flatMap((type): Size[] => {
    const price = type.prices.find((one) => one.location === place);
    if (price === undefined) return [];
    return [{ id: type.id, words: `${type.name}: ${capacity(type.cores, type.memoryMb, type.diskGb)}`, memoryMb: type.memoryMb, hourly: price.hourly ?? null, monthly: price.monthly ?? null }];
  });
  const cost = (size: Size) => size.hourly ?? (size.monthly === null ? Infinity : size.monthly / 730);
  return sizes.sort((a, b) => {
    const [first, second] = [cost(a), cost(b)];
    return first === second ? a.memoryMb - b.memoryMb || a.id.localeCompare(b.id) : first - second;
  });
}

export function imagesIn(options: Options, place: string): Options['images'] {
  return options.images.filter((image) => image.location == null || image.location === place);
}

/** Null when the provider does not say it. */
export function priceOf(size: Size, currency: string): string | null {
  const parts: string[] = [];
  if (size.monthly !== null) parts.push(`${currency} ${size.monthly.toFixed(2)} a month`);
  if (size.hourly !== null) parts.push(`${currency} ${size.hourly.toFixed(4)} an hour`);
  return parts.length === 0 ? null : parts.join(', ');
}

/** The most servers in one order (CVM-034). */
export const MOST_AT_ONCE = 10;

/** The price of all servers of an order; null for one server, or when the provider does not say it. */
export function totalOf(size: Size, currency: string, count: number): string | null {
  return count < 2 || size.monthly === null ? null : `${currency} ${(size.monthly * count).toFixed(2)} a month for all ${String(count)}`;
}

/** The rule of the hub, so a wrong name is said before anything is sent. */
export function nameProblem(name: string): string | null {
  return /^[a-z0-9](?:[a-z0-9-]{0,61}[a-z0-9])?$/.test(name) ? null : 'Use 1 to 63 small letters, digits and hyphens.';
}

export function stateOf(server: Pick<Server, 'state' | 'fault' | 'takesInstall' | 'device'>): string {
  switch (server.state) {
    case 'CREATING': return 'The provider is making it';
    case 'JOINING': return server.takesInstall ? 'Waiting for the install command on the server' : 'Installing Anima and joining this hub';
    case 'JOINED': return server.device == null ? 'Its device was removed from Devices' : 'In Devices';
    case 'FAILED': return server.fault ?? 'It did not become a device.';
  }
}

export function powerOf(server: FoundServer): string {
  switch (server.state) {
    case 'RUNNING': return 'running';
    case 'STARTING': return 'starting';
    case 'OFF': return 'off';
    case 'OTHER': return 'not running';
  }
}

export const isPending = (server: Pick<Server, 'state'>): boolean => server.state === 'CREATING' || server.state === 'JOINING';

/** What the servers of the account cost and may cost; with no prices, only how many it may have. */
export function spendingOf(account: Account): string {
  const servers = account.mostServers == null ? 'any number of servers' : `at most ${String(account.mostServers)} ${account.mostServers === 1 ? 'server' : 'servers'}`;
  if (account.currency === '') return servers.replace(/^a/, 'A');
  const cost = account.monthlyCost.toFixed(2);
  const month = account.monthlyLimit == null ? `${cost} a month, no monthly limit` : `${cost} of ${account.monthlyLimit.toFixed(2)} a month`;
  const unpriced = account.unpricedServers === 0 ? '' : `, without ${String(account.unpricedServers)} ${account.unpricedServers === 1 ? 'server' : 'servers'} of unknown price`;
  return `${account.currency} ${month}${unpriced}, ${servers}`;
}
