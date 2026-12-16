import { graphql } from '$lib/hub/generated';
import type { Hub } from '$lib/hub/hub';
import type { ProjectActivityQuery } from '$lib/hub/generated/graphql';

void graphql(`
  fragment ActivityPage on CommitConnection {
    edges { node { sha committedAt } }
    pageInfo { hasNextPage }
    read { stale at }
  }
`);

const ACTIVITY = graphql(`
  query ProjectActivity($a: ID!, $b: ID!, $c: ID!, $d: ID!, $second: Boolean!, $third: Boolean!, $fourth: Boolean!) {
    a: commits(repository: $a, first: 100) { ...ActivityPage }
    b: commits(repository: $b, first: 100) @include(if: $second) { ...ActivityPage }
    c: commits(repository: $c, first: 100) @include(if: $third) { ...ActivityPage }
    d: commits(repository: $d, first: 100) @include(if: $fourth) { ...ActivityPage }
  }
`);

type ActivityPage = ProjectActivityQuery['a'];
export type ReadActivity = (id: string) => Promise<ActivityPage | null>;
const DAY = 86400000;

export function dailyActivity(pages: readonly (ActivityPage | null)[], now: number) {
  const start = (Math.floor(now / DAY) - 27) * DAY;
  const days = Array.from({length:28},(_,index) => ({date:new Date(start + DAY * index).toISOString().slice(0,10), count:0}));
  let partial = false;
  for (const page of pages) {
    if (!page) { partial = true; continue; }
    const seen = new Set<string>();
    const covered = !page.pageInfo.hasNextPage;
    for (const {node} of page.edges) {
      const index = Math.floor((Date.parse(node.committedAt) - start) / DAY);
      const day = days[index];
      if (day && !seen.has(node.sha)) day.count++;
      seen.add(node.sha);
    }
    if (!covered || page.read.stale) partial = true;
  }
  return { days, partial, total: days.reduce((sum, day) => sum + day.count,0) };
}

// One queue per mounted Projects page. Limit concurrent forge reads and skip checks entirely.
export function activityReader(hub: Pick<Hub,'request'>): ReadActivity {
  const pending = new Map<string,(value: ActivityPage | null) => void>();
  const cache = new Map<string,{until:number; value:Promise<ActivityPage | null>}>();
  let busy = false;
  async function flush() {
    if (busy) return;
    busy = true;
    while (pending.size) {
      const batch = [...pending].slice(0,4);
      for (const [id] of batch) pending.delete(id);
      const [a,b,c,d] = batch.map(([id]) => id);
      if (!a) continue;
      const result = await hub.request(ACTIVITY,{a,b:b??a,c:c??a,d:d??a,second:!!b,third:!!c,fourth:!!d}).catch(() => null);
      const pages = result?.ok ? [result.value.a,result.value.b,result.value.c,result.value.d] : [];
      batch.forEach(([,resolve],i) => resolve(pages[i] ?? null));
    }
    busy = false;
  }
  return id => {
    const entry = cache.get(id);
    if (entry && (pending.has(id) || entry.until > Date.now())) return entry.value;
    const value = new Promise<ActivityPage | null>(resolve => pending.set(id,resolve));
    cache.set(id,{until:Date.now()+60000,value});
    queueMicrotask(() => void flush());
    return value;
  };
}
