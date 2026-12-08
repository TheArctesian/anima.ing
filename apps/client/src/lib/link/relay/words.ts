import type { LinkDevice, LinkRelay } from '../api';
import { timeText } from '../devices';

/** The words of the relay rows (HMD-087). A hosted hub is given its relay by Anima.ing (HMD-076), so its own
 * relay is the Anima.ing relay; on another hub it is the operator's. */
type Kind = LinkRelay['relay']['kind'];

const ENCRYPTED = 'Relayed traffic is encrypted from end to end; the relay cannot read it.';
const PUBLIC = 'A public relay that Anima.ing does not run carries the relayed traffic, encrypted.';
const GUIDE = 'To run a relay of your own, see “Run a relay of your own” in the setup guide of the link.';

export function relayTitle(kind: Kind, hosted: boolean): string {
  if (kind === 'SHARED') return 'Shared public relay';
  return hosted ? 'Anima.ing relay' : 'Your own relay';
}

export function relayNote(kind: Kind, hosted: boolean): string {
  if (kind === 'SHARED') return hosted ? PUBLIC : `${PUBLIC} ${GUIDE}`;
  return hosted ? `Set by Anima.ing for this hosted hub. ${ENCRYPTED}` : ENCRYPTED;
}

/** The relay that waits, in words: a move that the hub makes by itself (HMD-079, HMD-080), or one that the
 * operator announced and switches by hand. `null` when none waits. */
export function nextRelay(link: LinkRelay, hosted: boolean, locale?: string): { readonly title: string; readonly note: string; readonly nodes: readonly string[] } | null {
  if (link.next === null || link.next === undefined) return null;
  const { kind, nodes } = link.next;
  const words = relayTitle(kind, hosted);
  if (link.moveStartedAt === null || link.moveStartedAt === undefined) {
    return { title: `Announced: ${words}`, note: 'Announced by the operator. The hub does not change to it by itself.', nodes };
  }
  const to = { SHARED: 'a shared public relay', OWN: hosted ? 'the Anima.ing relay' : 'your own relay' }[kind];
  return {
    title: `Moving to ${to}`,
    note: `Started ${timeText(link.moveStartedAt, locale)}. Your devices learn the new address by themselves. The hub changes when each device of the last 30 days knows it, or after 7 days.`,
    nodes,
  };
}

/** How many devices are on a direct and on a relayed path; `null` when no device is. */
export function pathCounts(devices: readonly Pick<LinkDevice, 'path'>[]): string | null {
  const count = (path: LinkDevice['path']) => devices.filter((device) => device.path === path).length;
  const direct = count('DIRECT');
  const relayed = count('RELAYED');
  return direct + relayed === 0 ? null : `${String(direct)} direct, ${String(relayed)} relayed`;
}
