import type { Hub } from '$lib/hub/hub';
import type { LoadingClock } from '$lib/motion/loading/loading';
import { Sites } from '../toolbar/sites.svelte';
import { Tags } from '../toolbar/tags.svelte';
import { freshness, Listing } from './listing.svelte';

/** What the Devices screen keeps for one hub between its visits, so that a return to it asks the hub nothing. */
export class StandingDevices {
  readonly listing: Listing;
  readonly tags: Tags;
  readonly sites: Sites;
  readonly #hub: Hub;
  #readAt: string | undefined;

  constructor(hub: Hub, clock: LoadingClock) {
    this.#hub = hub;
    this.listing = new Listing(hub, clock);
    this.tags = new Tags(hub);
    this.sites = new Sites(hub);
  }

  /** Each visit: the list goes live once; the tags and the sites load again only when `freshness` changed. */
  visit(): void {
    this.listing.start();
    const now = freshness(this.#hub);
    if (now === this.#readAt) return;
    this.#readAt = now;
    void this.tags.load();
    void this.sites.load();
  }
}

const held = new WeakMap<Hub, StandingDevices>();

/** The clock of the first visit stays for the life of the hub. */
export function standingDevices(hub: Hub, clock: LoadingClock): StandingDevices {
  const known = held.get(hub);
  if (known !== undefined) return known;
  const made = new StandingDevices(hub, clock);
  held.set(hub, made);
  return made;
}

/** At sign-out: the live updates end and no device of the session stays for the next one. */
export function forgetStandingDevices(hub: Hub): void {
  held.get(hub)?.listing.stop();
  held.delete(hub);
}
