import { getContext, setContext, type Component, type Snippet } from 'svelte';
import { page } from '$app/state';

export interface Entry {
  path: string;
  content: Component;
  frame?: Component<{ children: Snippet }>;
}
type Register = (entry: Entry) => void;
const host = Symbol('signed-in pages');
const current = Symbol('retained page');

export function provideWorkspace(register: Register): void {
  setContext(host, register);
}

export function workspaceHost(): Register | undefined {
  return getContext<Register | undefined>(host);
}

interface Workspace {
  readonly active: boolean;
  discard?: () => void;
  readonly url: URL;
  readonly params: typeof page.params;
  readonly state: typeof page.state;
}

export function providePage(value: Workspace): void {
  setContext(current, value);
}

/** Outside a retained page the router still owns the current location. */
export function usePage(): Workspace {
  return getContext<Workspace | undefined>(current) ?? {
    active: true,
    get url() { return page.url; },
    get params() { return page.params; },
    get state() { return page.state; },
  };
}
