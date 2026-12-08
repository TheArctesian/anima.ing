import { getContext, setContext } from 'svelte';
import type { LimitsRead } from './api';

const KEY = Symbol('code-limits');

/** Gives the tool row of the Code inbox the way to read the limits (TH180); the route calls it, as it has the hub. */
export function provideLimits(read: LimitsRead): void {
  setContext(KEY, read);
}

/** The way to read the limits; `undefined` under a page that gave none, which then shows no limit. */
export function limitsRead(): LimitsRead | undefined {
  return getContext<LimitsRead | undefined>(KEY);
}
