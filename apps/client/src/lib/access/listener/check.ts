import { readAccessToken } from '$lib/desktop/token';
import { checkHubListener, type ListenerResult } from '$lib/desktop/hub-listener/shell';
import { readLink } from '$lib/desktop/link/shell';
import type { HubAddress, TokenProvider } from '$lib/hub/hub';
import { listenerGate, listenerProblem, needsListenerCheck, portOf, type ListenerProblem, type TokenRead } from './listener';

// An update restarts Link asynchronously. Until it reports its port the native check can
// return either "none" or "other". Link status only decides when to ask for fresh proof.
async function checkAfterLinkStart(origin: string): Promise<ListenerResult> {
  const first = await checkHubListener(origin);
  if (!first.ok || first.listener === 'own') return first;
  const port = portOf(origin);
  if (port === null) return first;

  // Allow three two-second Link watcher ticks, without waiting on an unrelated hub.
  for (const delay of [0, 200, 400, 800, 1200, 1600, 1800]) {
    if (delay > 0) await new Promise<void>((resolve) => setTimeout(resolve, delay));
    const link = await readLink();
    if (!link.ok || !link.value.joined || link.value.port !== port) return first;
    if (link.value.state === 'up') return checkHubListener(origin);
    if (link.value.state !== 'starting') return first;
  }
  return first;
}

// One gate for the page, shared by every token reader and the sign-in page (F-10).

/** Each answer stands for a few seconds. */
export const hubListeners = listenerGate({ check: checkAfterLinkStart, now: () => Date.now() });

/** Behind the listener check when the address is this computer's (F-10, S-1). */
export function gatedReader(reader: TokenProvider, address: HubAddress, desktop: boolean, read?: TokenRead): TokenProvider {
  return needsListenerCheck(address.origin, desktop) ? hubListeners.token(reader, read) : reader;
}

export function tokenFor(address: HubAddress, desktop: boolean, read?: TokenRead): TokenProvider {
  return gatedReader(readAccessToken, address, desktop, read);
}

export function forgetListener(origin: string): void {
  hubListeners.forget(origin);
}

/** Always a fresh answer: it is asked right before a password would be sent (F-10). */
export async function loopbackProblem(origin: string, desktop: boolean): Promise<ListenerProblem | null> {
  if (!needsListenerCheck(origin, desktop)) return null;
  hubListeners.forget(origin);
  const verdict = await hubListeners.verdict(origin);
  if (verdict.safe) return null;
  const link = await readLink();
  return listenerProblem(verdict, origin, link.ok ? link.value : null);
}
