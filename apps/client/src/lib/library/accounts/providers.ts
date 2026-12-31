/** The services that Library reads books and films from, and what each state of an account means. */
import type { LibraryConnectionsQuery } from '$lib/hub/generated/graphql';

export type ReadingAccount = LibraryConnectionsQuery['libraryConnections'][number];

/** `feed`: an RSS address that the hub reads. `approval`: a code that the person enters at the service. `browser`: the companion on a computer. */
export type Route = 'feed' | 'approval' | 'browser';

const ROUTES: Readonly<Record<string, readonly Route[]>> = {
  Audible: ['browser'],
  Goodreads: ['feed', 'browser'],
  Hardcover: ['approval'],
  Letterboxd: ['feed', 'browser'],
};

/** The ways to connect `service` here; none for one that only the command line connects. */
export const routesOf = (service: string): readonly Route[] => ROUTES[service] ?? [];

const FEED_HOSTS: Readonly<Record<string, string>> = { Goodreads: 'goodreads.com', Letterboxd: 'letterboxd.com' };

/** A paste that is an address of the service itself, so it can connect with no button. */
export function isFeedOf(service: string, text: string): boolean {
  const host = FEED_HOSTS[service];
  const url = URL.parse(text.trim());
  return host !== undefined && url?.protocol === 'https:' && (url.hostname === host || url.hostname.endsWith(`.${host}`)) && url.pathname.includes('rss');
}

/** Each service that can be connected here, and each other one that has an account. */
export function servicesOf(accounts: readonly ReadingAccount[]): readonly string[] {
  return [...new Set([...Object.keys(ROUTES), ...accounts.map((account) => account.provider)])];
}

interface Meaning {
  readonly words: string;
  /** The person must do something, or the last read failed. */
  readonly attention: boolean;
}

const OK: Meaning = { words: 'OK. Reads every six hours.', attention: false };
const QUEUED: Meaning = { words: 'Waiting for its next read.', attention: false };
const READING: Meaning = { words: 'Reading now.', attention: false };
const MEANINGS: Readonly<Record<string, Meaning>> = {
  ready: OK,
  queued: QUEUED,
  syncing: READING,
  waiting: { words: 'Waiting for your approval.', attention: true },
  retry: { words: 'Could not refresh. The hub tries again by itself.', attention: true },
  expired: { words: 'The approval ended. Disconnect it, then connect it again.', attention: true },
  'local-ready': { words: 'OK. The companion on your computer reads it.', attention: false },
  'local-queued': QUEUED,
  'local-syncing': READING,
  'local-waiting': { words: 'Finish the setup on your computer.', attention: true },
  'local-retry': { words: 'The companion could not refresh. Check the library page, and restart the companion if needed.', attention: true },
  'local-expired': { words: 'Sign in again on your computer.', attention: true },
};

export const meaningOf = (account: ReadingAccount): Meaning => MEANINGS[account.state] ?? { words: account.state, attention: false };
export const isLocal = (account: ReadingAccount): boolean => account.state.startsWith('local-');
export const canRefresh = (account: ReadingAccount): boolean => ['ready', 'retry', 'local-ready', 'local-retry'].includes(account.state);
