import { getContext, setContext, type Snippet } from 'svelte';

import type { HostingStore } from '../store.svelte';

export class HostingHead {
  inventory = $state<HostingStore>();
  actions = $state<Snippet | undefined>();
}

const KEY = Symbol('hosting head');

export function provideHead(): HostingHead {
  return setContext(KEY, new HostingHead());
}

export function useHead(): HostingHead {
  return getContext<HostingHead>(KEY);
}
