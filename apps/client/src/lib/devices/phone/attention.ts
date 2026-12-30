import { requests, problems, machines } from './api';
import type { PhoneRequestsQuery, PhoneProblemsQuery, PhoneMachinesQuery } from '$lib/hub/generated/graphql';
import type { Hub } from '$lib/hub/hub';
import { shownStatus, shownLabel } from '../status/precedence';

type Request = PhoneRequestsQuery['agentThreads']['nodes'][number];
type Machine = PhoneMachinesQuery['devices']['edges'][number]['node'];
type Problem = PhoneProblemsQuery['devices']['edges'][number]['node'];

interface Page<T> {
  readonly nodes: readonly T[];
  readonly pageInfo: { hasNextPage: boolean; endCursor: string | null };
}

export async function collect<T extends { id: string }>(
  read: (after: string | null) => Promise<Page<T> | null>,
  active: () => boolean,
): Promise<readonly T[] | null> {
  const seen = new Set<string>();
  const rows = new Map<string, T>();
  let cursor: string | null = null;
  while (active()) {
    const page: Page<T> | null = await read(cursor);
    if (page === null) return null;
    for (const row of page.nodes) rows.set(row.id, row);
    if (!page.pageInfo.hasNextPage) return [...rows.values()];
    cursor = page.pageInfo.endCursor;
    if (!cursor || seen.has(cursor)) return null;
    seen.add(cursor);
  }
  return null;
}

export async function attention(hub: Hub, active: () => boolean) {
  const [threads, devices, fleet] = await Promise.all([
    collect<Request>(async (after) => {
      const result = await hub.request(requests, { after });
      return result.ok ? result.value.agentThreads : null;
    }, active),
    collect<Problem>(async (after) => {
      const result = await hub.request(problems, { after });
      if (!result.ok) return null;
      const { edges, pageInfo } = result.value.devices;
      return { nodes: edges.map(({ node }) => node), pageInfo };
    }, active),
    collect<Machine>(async (after) => {
      const result = await hub.request(machines, { after });
      if (!result.ok) return null;
      const { edges, pageInfo } = result.value.devices;
      return { nodes: edges.map(({ node }) => node), pageInfo };
    }, active),
  ]);
  return { threads, devices, fleet };
}

export type Attention = Awaited<ReturnType<typeof attention>>;

export function inbox(data: Attention, names: ReadonlyMap<string, string>, now: number) {
  const fleetNames = new Map(data.fleet?.map(({ id, name }) => [id, name]));
  const holds = (data.fleet ?? []).flatMap(({ id, name, work }) => {
    const until = work?.heldOffUntil;
    return until && Date.parse(until) > now ? [{ deviceId: id, name, until }] : [];
  });
  const counts = new Map<string, number>();
  const threads = (data.threads ?? []).filter((row) => row.state === 'needs_you');
  const alerts = (data.devices ?? []).flatMap((device) => {
    const status = shownStatus(device, now);
    if (status !== 'DOWN' && status !== 'DEGRADED') return [];
    return device.checks.filter((check) => !check.paused && (check.status === 'DOWN' || check.status === 'DEGRADED'))
      .map((check) => ({ deviceId: device.id, name: device.name, id: check.id, label: shownLabel(check.status), check: check.name, at: check.lastHeartbeat?.at }));
  });
  for (const { deviceId } of [...threads, ...alerts, ...holds]) {
    if (deviceId !== null) counts.set(deviceId, (counts.get(deviceId) ?? 0) + 1);
  }
  return {
    incomplete: data.fleet === null || data.devices === null || data.threads === null,
    counts, alerts, holds, fleetNames, total: threads.length + alerts.length + holds.length,
    threads: threads.map((row) => ({ ...row, name: row.deviceId === null ? 'Hub' : fleetNames.get(row.deviceId) ?? names.get(row.deviceId) ?? row.deviceId })),
  };
}
