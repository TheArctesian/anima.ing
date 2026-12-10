import { getContext, setContext } from 'svelte';
import type { NodesRead } from './api';

const KEY = Symbol('code-nodes');

/** Gives the Code inbox the way to read the other nodes (TH183); the route calls it, as it has the hub. */
export function provideNodes(read: NodesRead): void {
  setContext(KEY, read);
}

/** The way to read the other nodes; `undefined` under a page that gave none, which then shows only this computer. */
export function nodesRead(): NodesRead | undefined {
  return getContext<NodesRead | undefined>(KEY);
}
