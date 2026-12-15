import { untrack } from 'svelte';
import type { Hub } from '$lib/hub/hub';
import type { LoadingClock } from '$lib/motion/loading/loading';
import type { CardDevice } from '../api';
import { Sites } from '../toolbar/sites.svelte';
import { Tags } from '../toolbar/tags.svelte';
import { freshness, Listing } from './listing.svelte';

const refusals = (hub: Hub): number => hub.status.current.refusals ?? 0;

/** What the Devices screen keeps for one hub between its visits, so that a return to it shows the rows at once. */
export class StandingDevices {
  readonly listing: Listing;
  readonly tags: Tags;
  readonly sites: Sites;
  readonly #hub: Hub;
  readonly #stopWatch: () => void;
  #readAt: string | undefined;

  constructor(hub: Hub, clock: LoadingClock) {
    this.#hub = hub;
    this.listing = new Listing(hub, clock);
    this.tags = new Tags(hub);
    this.sites = new Sites(hub);
    const refusedBefore = untrack(() => refusals(hub));
    // The hub status is the one place that hears a refusal, over HTTP or the socket (FND-007).
    this.#stopWatch = $effect.root(() => {
      $effect(() => {
        if (refusals(hub) !== refusedBefore) untrack(() => forgetStandingDevices(hub));
      });
    });
  }

  /**
   * Each visit, before the list loads: the list goes live once and its page is read again behind the held rows; the tags
   * and the sites load again only after a write of this client, a shown copy or a device write of any client.
   * Returns the end of the visit.
   */
  visit(): () => void {
    // Untracked: a new list must not count as a new visit.
    untrack(() => {
      if (this.listing.list !== null) this.listing.returned();
      this.listing.start();
      this.listing.shown = true;
      const now = `${freshness(this.#hub)} ${String(this.listing.filterWrites)}`;
      if (now === this.#readAt) return;
      this.#readAt = now;
      void this.tags.load();
      void this.sites.load();
    });
    return () => {
      this.listing.shown = false;
    };
  }

  /** Ends the live updates and drops each row, tag and site of the session. */
  drop(): void {
    this.#stopWatch();
    this.listing.forget();
    this.tags.names = [];
    this.tags.error = null;
    this.sites.forget();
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

/** The row that the held list shows for device `id`, if any: the detail page draws its header from it before the hub answers. */
export function listedDevice(hub: Hub, id: string): CardDevice | null {
  return untrack(() => held.get(hub)?.listing.list?.devices.find((device) => device.id === id)) ?? null;
}

/** At a sign-out or a refusal by the hub: the live updates end and no device of the session stays for the next one. */
export function forgetStandingDevices(hub: Hub): void {
  held.get(hub)?.drop();
  held.delete(hub);
}

/** For an effect of the shell: a signed-out page may keep this page and this hub (FND-007). */
export function forgetAtSignOut(hub: Hub, signedOut: boolean): void {
  if (signedOut) untrack(() => forgetStandingDevices(hub));
}
