import type { eventsApi } from './api';
import { eventVariables, type LogFilter } from './log';
import { eventCsv } from './timeline';

/** Freeze the interval once, independent of the live feed's rolling window. */
export async function exportEvents(list: ReturnType<typeof eventsApi>['list'], filter: LogFilter, now: Date,
  { signal, progress }: {signal: AbortSignal; progress: (count:number) => void}) {
  const variables = eventVariables(filter,now);
  const bounds = {...variables.filter,until:variables.filter?.until ?? now.toISOString()};
  const parts: BlobPart[] = [eventCsv([])];
  const seen = new Set<string>();
  let count = 0;
  let after: string | undefined;
  do {
    signal.throwIfAborted();
    const page = await list({...variables,filter:bounds,after});
    signal.throwIfAborted();
    if (!page.ok) throw new Error('Events unavailable');
    const {edges,pageInfo} = page.value;
    if (edges.length) parts.push('\r\n',eventCsv(edges.map(edge => edge.node),false));
    count += edges.length;
    progress(count);
    if (!pageInfo.hasNextPage) break;
    after = pageInfo.endCursor ?? undefined;
    if (!after || seen.has(after)) throw new Error('Invalid event cursor');
    seen.add(after);
  } while (after);
  return new Blob(parts,{type:'text/csv;charset=utf-8'});
}
