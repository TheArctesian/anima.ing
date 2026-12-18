import { invoke } from '@tauri-apps/api/core';
import { IOS_BUNDLE_ID, listingFrom, lookupUrl } from '$lib/store-updates/app-store';
import { feedUrl, feedVersionFrom, type PhoneTarget } from '$lib/store-updates/feed';
import type { StoreListing } from '$lib/store-updates/notice';
import { listingFor } from '$lib/store-updates/source';
import { isAndroid } from '$lib/platform/mobile';

const ASKED_KEY = 'anima.store-updates.asked-automatic';

/** The edge of UPD-017: every call that leaves the page is here. The pure rules are in `$lib/store-updates`. */
export interface StorePort {
  /** The version to compare with and the page "Update" opens; `null` when no source gives one. */
  listing(): Promise<StoreListing | null>;
  runningVersion(): Promise<string | null>;
  open(pageUrl: string): Promise<void>;
  wasAskedAutomaticUpdates(): boolean;
  markAskedAutomaticUpdates(): void;
}

/** One public read; a network or parse failure is no answer, and the next check tries again. */
async function readPublic(url: string): Promise<unknown> {
  try {
    // eslint-disable-next-line no-restricted-globals -- The public App Store lookup and the release host feed are outside the hub API (UPD-017).
    const reply = await fetch(url);
    return reply.ok ? ((await reply.json()) as unknown) : null;
  } catch {
    return null;
  }
}

export function storeTarget(agent: { readonly userAgent: string } = navigator): PhoneTarget {
  return isAndroid(agent) ? 'android' : 'ios';
}

export function phoneStore(target: PhoneTarget): StorePort {
  return {
    async listing() {
      const [lookup, feed] = await Promise.all([
        target === 'ios' ? readPublic(lookupUrl(IOS_BUNDLE_ID)) : null,
        readPublic(feedUrl(target)),
      ]);
      return listingFor(target, { storeListing: listingFrom(lookup, IOS_BUNDLE_ID), feedVersion: feedVersionFrom(feed) });
    },
    async runningVersion() {
      try {
        const { getVersion } = await import('@tauri-apps/api/app');
        return await getVersion();
      } catch {
        return null;
      }
    },
    async open(pageUrl) {
      // The shell takes only an https address (`phone_browser.rs`) and hands it to the system.
      await invoke('system_browser_open', { url: pageUrl });
    },
    wasAskedAutomaticUpdates: () => localStorage.getItem(ASKED_KEY) === 'yes',
    markAskedAutomaticUpdates() {
      localStorage.setItem(ASKED_KEY, 'yes');
    },
  };
}
