import type { HubResult } from '$lib/hub/hub';
import type { ThreadSummary } from '../../mobile/api';
import type { NodesRead } from './api';
import type { ListedNode, NodeTag } from './tag';

const POLL_MS = 30_000;
const MAX_PAGES = 20;

async function readThreads(read: NodesRead): Promise<HubResult<readonly ThreadSummary[]>> {
  const found: ThreadSummary[] = [];
  let after: string | null = null;
  for (let page = 0; page < MAX_PAGES; page += 1) {
    const result = await read.api.inbox(after);
    if (!result.ok) return result;
    found.push(...result.value.nodes);
    if (!result.value.pageInfo.hasNextPage || result.value.pageInfo.endCursor == null) break;
    after = result.value.pageInfo.endCursor;
  }
  return { ok: true, value: found };
}

/** What the Code inbox knows of the other nodes: the hub's threads and devices, read now and every 30 seconds while the page is open (TH183). */
export class NodesState {
  #read = $state.raw<NodesRead>();
  summaries = $state.raw<readonly ThreadSummary[]>([]);
  devices = $state.raw<readonly ListedNode[]>([]);
  /** The words of the last failed read, kept beside the rows that stay; `null` when the last read worked. */
  problem = $state<string | null>(null);

  /** Whether the page has a hub to read: without it the inbox shows only this computer. */
  readonly reading = $derived(this.#read !== undefined);
  /** The hub's ID of this computer, once found. */
  readonly hereId = $derived(this.#read?.here() ?? null);
  /** The nodes of the hub, this computer marked. */
  readonly nodes = $derived(this.devices.map((node): ListedNode => ({ ...node, here: node.id === this.hereId })));
  /** This computer as the rows name it; `null` while the page does not know it. */
  readonly hereTag = $derived.by((): NodeTag | null => {
    if (this.hereId === null) return null;
    const node = this.nodes.find((each) => each.id === this.hereId);
    return { id: this.hereId, name: node?.name ?? 'This computer', here: true };
  });
  /** This computer's node for the grouped list, with the state the hub reads; a plain one while the hub lists none. */
  readonly nodesWithHere = $derived.by((): readonly ListedNode[] => {
    const tag = this.hereTag;
    if (tag === null || this.nodes.some((node) => node.here)) return this.nodes;
    return [{ ...tag, os: null, distribution: null, status: null }, ...this.nodes];
  });

  /** Reads the nodes and keeps reading them; the result stops it. */
  watch(read: NodesRead): () => void {
    this.#read = read;
    let open = true;
    let busy = false;
    const load = async (): Promise<void> => {
      if (busy) return;
      busy = true;
      const [devices, threads] = await Promise.all([read.nodes(), readThreads(read)]);
      busy = false;
      if (!open) return;
      if (devices.ok) this.devices = devices.value;
      if (threads.ok) this.summaries = threads.value;
      this.problem = !devices.ok ? devices.error.message : !threads.ok ? threads.error.message : null;
    };
    void load();
    const timer = setInterval(() => void load(), POLL_MS);
    return () => {
      open = false;
      clearInterval(timer);
      this.#read = undefined;
    };
  }
}
