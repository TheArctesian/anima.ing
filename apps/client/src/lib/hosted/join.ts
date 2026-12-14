import type { DeviceLinkStatus, Joined, LinkProblem, LinkResult } from '$lib/desktop/link/shell';
import type { HubAddress, HubResult } from '$lib/hub/hub';
import { deviceLinkAddress } from '$lib/link/devices';
import { openAccess, type HubAccess } from './access';
import { answer, refusal, type Answer, type Problem } from './account';

export interface JoinParts {
  readonly join: (invite: string) => Promise<LinkResult<Joined>>;
  readonly link: () => Promise<LinkResult<DeviceLinkStatus>>;
  /** Trades the claim with the hub at `address` for this device's token; the request carries no token. */
  readonly claim: (address: HubAddress, claim: string) => Promise<HubResult<string>>;
  /** Removes the access token kept for `address`; rejects when the key store refuses. */
  readonly clearToken: (address: HubAddress) => Promise<void>;
  readonly writeToken: (address: HubAddress, token: string) => Promise<void>;
  /** Saves the hub address of the app and marks it hosted. */
  readonly saveAddress: (origin: string) => void;
}

/** A link that did not answer is a network problem; only the hub's own answers are a refusal; the rest fails on this device (M2-9). */
const OFFLINE_LINK: ReadonlySet<LinkProblem> = new Set(['no-answer']);
const REFUSED_LINK: ReadonlySet<LinkProblem> = new Set(['refused', 'bad-invite']);

function linkProblem(problem: LinkProblem): Problem {
  if (OFFLINE_LINK.has(problem)) return 'offline';
  return REFUSED_LINK.has(problem) ? 'refused' : 'device';
}
const OFFLINE_HUB: ReadonlySet<string> = new Set(['unreachable', 'UNAVAILABLE']);

/**
 * Joins and signs in with no step of the person (hosted-mode.md Section 4.3, R-129). The address is saved only after the
 * new token is kept, so no hub's token goes to a different hub. Nothing of `access` is shown or logged.
 */
export async function joinHostedHub(access: HubAccess, parts: JoinParts): Promise<Answer<void>> {
  const opened = openAccess(access);
  if (opened === null) return refusal('refused');
  const port = await linkPort(opened.invite, parts);
  if (!port.ok) return port;
  const address = deviceLinkAddress(port.value);
  if (address === null) return refusal('refused');
  const token = await signIn(address, opened.claim, parts);
  if (!token.ok) return token;
  parts.saveAddress(address.origin);
  return answer(undefined);
}

async function linkPort(invite: string | null, parts: JoinParts): Promise<Answer<number>> {
  if (invite !== null) {
    const joined = await parts.join(invite);
    if (!joined.ok) return refusal(linkProblem(joined.problem));
    return answer(joined.value.port);
  }
  const link = await parts.link();
  if (!link.ok) return refusal(linkProblem(link.problem));
  if (!link.value.joined || link.value.port === undefined) return refusal('refused');
  return answer(link.value.port);
}

async function signIn(address: HubAddress, claim: string, parts: JoinParts): Promise<Answer<void>> {
  const kept = await keyStore(() => parts.clearToken(address));
  if (kept !== null) return refusal(kept);
  const token = await parts.claim(address, claim);
  if (!token.ok) return refusal(OFFLINE_HUB.has(token.error.code) ? 'offline' : 'refused');
  const written = await keyStore(() => parts.writeToken(address, token.value));
  return written === null ? answer(undefined) : refusal(written);
}

async function keyStore(change: () => Promise<void>): Promise<Problem | null> {
  try {
    await change();
    return null;
  } catch {
    return 'device';
  }
}

