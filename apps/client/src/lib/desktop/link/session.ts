// The link of this computer for one direct session (K4 Section 15.1). No failure is an error on screen: the session
// then goes through the hub.
import { invoke, isTauri } from '@tauri-apps/api/core';

/** The key of one session; the hub gives an address for it. `undefined` in a browser, on a phone and in an older app. */
export async function sessionKey(): Promise<string | undefined> {
  if (!isTauri()) return undefined;
  try {
    const key: unknown = await invoke('link_session_key');
    return typeof key === 'string' && key !== '' ? key : undefined;
  } catch {
    return undefined;
  }
}

/** Goes to the device at `address`, a secret. The loopback port, or `undefined` with no direct path in `withinMs`. */
export async function openSessionPort(viewerKey: string, address: string, withinMs: number): Promise<number | undefined> {
  try {
    const port: unknown = await invoke('link_session_open', { offered: { viewerKey, address, withinMs } });
    return Number.isInteger(port) && (port as number) > 0 && (port as number) < 65_536 ? (port as number) : undefined;
  } catch {
    return undefined;
  }
}
