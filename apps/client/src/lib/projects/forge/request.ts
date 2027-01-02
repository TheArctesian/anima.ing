import type { Hub, HubResult } from '$lib/hub/hub';
import type { ForgePage, ForgeRead } from './types';

export type Asker = Pick<Hub, 'request'>;

interface Connection<T> {
  readonly edges: readonly { readonly node: T }[];
  readonly pageInfo: { readonly hasNextPage: boolean; readonly endCursor: string | null };
  readonly read: ForgeRead;
}

export const pageOf = <T>({ edges, pageInfo, read }: Connection<T>): ForgePage<T> => ({
  rows: edges.map((edge) => edge.node),
  next: pageInfo.hasNextPage ? pageInfo.endCursor : null,
  read,
});

export const paged = <T>(result: HubResult<Connection<T>>): HubResult<ForgePage<T>> => (result.ok ? { ok: true, value: pageOf(result.value) } : result);

/** `fresh` skips the hub's short cache (PRJ-032). */
export interface PageAsk {
  readonly after?: string | null;
  readonly fresh?: boolean;
}

export const asked = (repository: string, ask: PageAsk) => ({ repository, after: ask.after ?? null, fresh: ask.fresh ?? false });
