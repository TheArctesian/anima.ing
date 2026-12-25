import type { DeviceStatus } from '$lib/devices/card/card';
import type { HeartbeatPage } from '$lib/checks/api';
import type { HubResult } from '$lib/hub/hub';

export interface DownSince {
  readonly at: string;
  /** Every heartbeat that was read is Down, so the failure may be older. */
  readonly orEarlier: boolean;
}

export type HeartbeatReader = (checkId: string, first: number, after: null) => Promise<HubResult<HeartbeatPage | null>>;

/** The most that the hub gives in one page. */
const PAGE = 500;

/** The first beat of the unbroken Down run that is newest; `beats` are newest first. */
export function downRun(beats: readonly { readonly at: string; readonly status: DeviceStatus }[]): DownSince | null {
  const end = beats.findIndex((beat) => beat.status !== 'DOWN');
  const first = beats[(end === -1 ? beats.length : end) - 1];
  return first === undefined ? null : { at: first.at, orEarlier: end === -1 };
}

/** The oldest failure among the checks that are Down now: the device has been Down since then. */
export async function readDownSince(read: HeartbeatReader, checkIds: readonly string[]): Promise<HubResult<DownSince | null>> {
  const pages = await Promise.all(checkIds.map((id) => read(id, PAGE, null)));
  const runs: DownSince[] = [];
  for (const page of pages) {
    if (!page.ok) return page;
    const run = downRun(page.value?.edges.map((edge) => edge.node) ?? []);
    if (run !== null) runs.push(run);
  }
  return { ok: true, value: runs.toSorted((a, b) => Date.parse(a.at) - Date.parse(b.at))[0] ?? null };
}
