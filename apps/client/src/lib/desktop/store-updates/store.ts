import { invoke } from '@tauri-apps/api/core';
import { IOS_BUNDLE_ID, listingFrom, lookupUrl } from '$lib/store-updates/app-store';
import type { StoreListing } from '$lib/store-updates/notice';

const ASKED_KEY = 'anima.store-updates.asked-automatic';

/** The edge of UPD-017: every call that leaves the page is here. The pure rules are in `notice.ts`. */
export interface StorePort {
  /** The listing of this application in its store; `null` when the store lists none or cannot be read. */
  listing(): Promise<StoreListing | null>;
  runningVersion(): Promise<string | null>;
  open(pageUrl: string): Promise<void>;
  wasAskedAutomaticUpdates(): boolean;
  markAskedAutomaticUpdates(): void;
}

/** The App Store on iOS. A network or parse failure is a missing listing: the next check tries again. */
export const appStore: StorePort = {
  async listing() {
    try {
      // eslint-disable-next-line no-restricted-globals -- The public App Store lookup is outside the hub API (UPD-017).
      const reply = await fetch(lookupUrl(IOS_BUNDLE_ID));
      return reply.ok ? listingFrom(await reply.json(), IOS_BUNDLE_ID) : null;
    } catch {
      return null;
    }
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
    // The shell takes only an https address (`phone_browser.rs`), and it opens the page in the store app.
    await invoke('system_browser_open', { url: pageUrl });
  },
  wasAskedAutomaticUpdates: () => localStorage.getItem(ASKED_KEY) === 'yes',
  markAskedAutomaticUpdates() {
    localStorage.setItem(ASKED_KEY, 'yes');
  },
};
