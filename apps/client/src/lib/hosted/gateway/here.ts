import { capabilities } from '$lib/platform/platform';
import { GATEWAY_ENTER_PATH, gatewayInFront, gatewaySignOut, mayEnterGatewayNow } from '$lib/hub/hub';
import { markHosted } from '../mark';
import { createAttendance, hearActs } from './attendance';

const ENTERED_KEY = 'anima.gatewayEntered';
const LEFT_KEY = 'anima.gatewayLeft';

let asked: Promise<boolean> | undefined;
const person = createAttendance();

function session(): Storage | null {
  try {
    return sessionStorage;
  } catch {
    // A privacy mode that refuses storage.
    return null;
  }
}

/** Whether this page came through the hosted hubs' gateway (HMD-059); a hub behind it is marked hosted (R-222, HMD-038). */
export function behindGateway(): Promise<boolean> {
  if (capabilities().keyStore) return Promise.resolve(false);
  asked ??= gatewayInFront(location.origin).then((behind) => {
    if (behind) {
      try {
        markHosted(localStorage, location.origin);
      } catch {
        // The mark only changes words; without storage the page still works.
      }
    }
    return behind;
  });
  return asked;
}

export function leftGateway(): boolean {
  return session()?.getItem(LEFT_KEY) === '1';
}

/** What each request of a browser's page says of the person at it (SF-239). */
export const personHere = (): boolean => person.attended();

/** Hears the person at this page; behind the gateway, `tell` sends a request when the page itself sends none. */
export function watchPerson(tell: () => void): () => void {
  return hearActs(window, (event) => {
    person.saw(event, () => void behindGateway().then((behind) => {
      if (behind) tell();
    }));
  });
}

/** Whether no person used this page for a while: its session ended for that, or is about to. */
export function unusedPage(now: number = Date.now()): boolean {
  return person.unused(now);
}

/**
 * Whether the browser may go to the entry by itself: not after a sign-out, not right after an entry (no loop), and not
 * when no person uses the page, since the account site may still know the browser and would sign it in again (SF-239).
 */
export function mayEnterByItself(now: number = Date.now()): boolean {
  if (leftGateway() || unusedPage(now)) return false;
  const last = Number(session()?.getItem(ENTERED_KEY) ?? Number.NaN);
  return mayEnterGatewayNow(Number.isFinite(last) ? last : null, now);
}

export function enterGateway(now: number = Date.now()): void {
  const store = session();
  store?.removeItem(LEFT_KEY);
  store?.setItem(ENTERED_KEY, String(now));
  location.assign(GATEWAY_ENTER_PATH);
}

/** Ends the gateway's session after the hub ended its own (HMD-062); `kept`: the gateway did not confirm. */
export async function signOutOfGateway(): Promise<'none' | 'left' | 'kept'> {
  if (!(await behindGateway())) return 'none';
  if (!(await gatewaySignOut(location.origin))) return 'kept';
  session()?.setItem(LEFT_KEY, '1');
  return 'left';
}
