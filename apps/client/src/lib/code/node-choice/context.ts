import { getContext, setContext } from 'svelte';
import type { NodesRead } from './api';

const KEY = Symbol('code-node-choice');

export interface NodeChoosing {
  readonly read: NodesRead;
  /** Hands the start to the Code view of another node (the page opens it with this device). */
  readonly choose: (device: string) => void;
}

/** Gives the start question the way to read the nodes and to pick one (TH182); the route calls it, as it has the hub. */
export function provideNodeChoice(choosing: NodeChoosing): void {
  setContext(KEY, choosing);
}

/** The chooser's data; `undefined` under a page that gave none, which then shows no chooser. */
export function nodeChoice(): NodeChoosing | undefined {
  return getContext<NodeChoosing | undefined>(KEY);
}
