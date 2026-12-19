import type { CatalogueEntry } from '../api';

/** One offer of account discovery for the workload `app` (HOST-061). */
export interface CloudOffer {
  readonly id: string;
  readonly model: 'owned' | 'byoc' | 'managed';
  readonly region: string;
  readonly arch: string;
  readonly cpu: number;
  readonly memory_mib: number;
  readonly disk_gib: number;
  readonly stock: 'available' | 'unavailable' | 'unknown';
  readonly capabilities: readonly string[];
  readonly monthly_usd_cents: number | null;
}

/** The page of account discovery, as the desktop shell gives it. It never permits an order. */
export interface CloudPage {
  readonly version: number;
  readonly reason: string;
  readonly offers: readonly CloudOffer[];
  readonly can_order: boolean;
  readonly expires_at?: number;
}

/** The needs of the entry as the filters of the read; the shell fixes the workload. */
export interface CloudNeeds {
  readonly min_memory_mib?: number;
  readonly min_disk_gib?: number;
  readonly gpu: boolean;
}

export interface CloudGroup {
  readonly model: CloudOffer['model'];
  readonly label: string;
  readonly offers: readonly CloudOffer[];
}

export interface LeftOut {
  readonly id: string;
  readonly label: string;
  readonly reason: string;
}

export const ORDER_REASON = 'Ordering a machine for an application is not built (HOST-062).';
export const NOT_ALLOWED = 'The licence of this application does not allow paid hosting.';
export const NOT_READ = 'Nobody read the licence of this application, so Anima Cloud does not offer it.';

/** R-911: your hardware, then a connected cloud account, then Anima Cloud. */
const GROUPS: readonly { readonly model: CloudOffer['model']; readonly label: string }[] = [
  { model: 'owned', label: 'Your hardware' },
  { model: 'byoc', label: 'Connected cloud' },
  { model: 'managed', label: 'Anima Cloud' },
];

const MIB_IN_GIB = 1024;

type Entry = Pick<CatalogueEntry, 'needs' | 'paidHosting'>;

export function cloudNeeds(entry: Entry): CloudNeeds {
  const needs = entry.needs;
  if (!needs) return { gpu: false };
  return { min_memory_mib: needs.memoryMib, ...(needs.diskGib == null ? {} : { min_disk_gib: needs.diskGib }), gpu: needs.gpu === 'REQUIRED' };
}

function refusal(offer: CloudOffer, entry: Entry): string | null {
  if (offer.model === 'managed' && !entry.paidHosting) return NOT_READ;
  if (offer.model === 'managed' && !entry.paidHosting?.allowed) return NOT_ALLOWED;
  if (offer.stock === 'unavailable') return 'Out of stock.';
  if (offer.stock !== 'available') return 'Stock unknown.';
  const needs = entry.needs;
  if (!needs) return null;
  if (offer.memory_mib < needs.memoryMib) return 'Too little memory.';
  if (needs.diskGib != null && offer.disk_gib < needs.diskGib) return 'Too little disk.';
  if (needs.gpu === 'REQUIRED' && !offer.capabilities.includes('gpu')) return 'No GPU.';
  return null;
}

/** HOST-061: the offers that can take the entry in their groups, in order, and each other offer with its reason. */
export function place(entry: Entry, offers: readonly CloudOffer[]): { readonly groups: readonly CloudGroup[]; readonly leftOut: readonly LeftOut[] } {
  const label = (model: CloudOffer['model']) => GROUPS.find((group) => group.model === model)?.label ?? model;
  const leftOut: LeftOut[] = [];
  const fit: CloudOffer[] = [];
  for (const offer of offers) {
    const reason = refusal(offer, entry);
    if (reason === null) fit.push(offer);
    else leftOut.push({ id: offer.id, label: label(offer.model), reason });
  }
  const groups = GROUPS.map(({ model, label: name }) => ({ model, label: name, offers: fit.filter((offer) => offer.model === model) }));
  return { groups: groups.filter((group) => group.offers.length > 0), leftOut };
}

export function price(offer: Pick<CloudOffer, 'monthly_usd_cents'>): string {
  return offer.monthly_usd_cents === null ? 'Price unknown' : `USD ${(offer.monthly_usd_cents / 100).toFixed(2)}/month estimated`;
}

export function shape(offer: CloudOffer): string {
  const memory = offer.memory_mib >= MIB_IN_GIB ? `${String(offer.memory_mib / MIB_IN_GIB)} GiB` : `${String(offer.memory_mib)} MiB`;
  return `${offer.region} · ${String(offer.cpu)} CPU · ${memory} memory · ${String(offer.disk_gib)} GiB disk`;
}

/** The reason of account discovery in words; empty when it observed offers. */
export function availability(reason: string): string {
  switch (reason) {
    case 'observed': return '';
    case 'no_match': return 'No cloud place has what this application needs.';
    case 'capacity_unconfigured': return 'Cloud places for applications are not configured yet.';
    case 'plan_ineligible': return 'This account plan does not include cloud places.';
    case 'refresh_required': return 'Availability expired. Refresh to check again.';
    case 'hub_unavailable': return 'Your hosted hub is unavailable.';
    default: return 'Inventory unavailable. Try refreshing.';
  }
}
