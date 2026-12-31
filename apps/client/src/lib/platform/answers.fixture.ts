import { browserCapabilities } from './browser';
import type { Capabilities } from './capabilities';

// The answers a test mocks `$lib/platform/platform` with.

export const DESKTOP_MAC: Capabilities = {
  keyStore: true,
  webViewTabs: true,
  workspacePreviews: false,
  popOut: false,
  updates: true,
  processLog: true,
  thisMachine: true,
  daemonLocation: true,
  systemSettings: true,
  builds: true,
  mcpPermissions: true,
  agentThreads: true,
  localModels: true,
  commandLine: true,
  stayAwake: true,
  voiceControl: true,
  localHub: true,
  deviceLink: true,
  cloudAccount: true,
  accountSession: false,
  storePurchases: false,
  runnerReport: false,
  haptics: false,
  remoteDisplay: false,
  storeUpdates: false,
  overlayTitleBar: true,
  framelessWindow: false,
  recentCopy: true,
};

export const BROWSER: Capabilities = browserCapabilities;

/** The mobile app on Android: the key store, the device link, the account sign-in and no desktop-only feature (MOB-004). */
export const MOBILE: Capabilities = { ...browserCapabilities, keyStore: true, deviceLink: true, cloudAccount: true, runnerReport: true, workspacePreviews: true, storeUpdates: true };

/** The mobile app on an iPhone or an iPad: it also signs in inside the app (mobile plan M3-5) and plays haptics (M4-4). */
export const MOBILE_APPLE: Capabilities = { ...MOBILE, accountSession: true, storePurchases: true, haptics: true, remoteDisplay: true };
