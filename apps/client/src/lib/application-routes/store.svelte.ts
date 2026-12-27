import { reconcileRows } from '$lib/page/workspace/rows';
import { SvelteMap, SvelteSet } from 'svelte/reactivity';
import type { HubError, HubResult } from '$lib/hub/hub';
import type { ApplicationRoute, RouteCalls } from './api';
import type { Added } from './adding/api';
import { matches } from '$lib/hosting/toolbar/toolbar';
import { filterCounts, filtered, isNotLinux, isStream, type RouteFilter, type RouteView } from './route';

export type ReadStatus = 'idle' | 'loading' | 'ready' | 'failed';

/** The hub says that it cannot route only when it refuses a check (R-366); the section then shows that in place of the list. */
export class RoutesStore {
  status = $state<ReadStatus>('idle');
  problem = $state('');
  olderHub = $state(false);
  routes = $state.raw<readonly ApplicationRoute[]>([]);
  // eslint-disable-next-line svelte/prefer-svelte-reactivity -- replaced whole at each read, never changed in place
  deviceNames = $state.raw<ReadonlyMap<string, string>>(new Map());
  filter = $state<RouteFilter>('ALL');
  view = $state<RouteView>('routes');
  /** A part of the name of a route (HSE-021). */
  search = $state('');
  machine = $state('');

  get machines() {
    return [...new SvelteSet(this.routes.filter((route) => route.kind !== 'REDIRECT').map((route) => route.deviceId))]
      .filter(Boolean)
      .map((id) => ({ id, name: this.deviceNames.get(id) ?? id }))
      .sort((a, b) => a.name.localeCompare(b.name));
  }
  /** When the routes last loaded, in milliseconds since the epoch (HSE-021). */
  readAt = $state<number | null>(null);
  selected = $state<string | null>(null);
  notLinux = $state(false);
  // eslint-disable-next-line svelte/prefer-svelte-reactivity -- replaced whole at each check, never changed in place
  checking = $state.raw<ReadonlySet<string>>(new Set());
  // eslint-disable-next-line svelte/prefer-svelte-reactivity -- replaced whole at each check, never changed in place
  checkProblems = $state.raw<ReadonlyMap<string, string>>(new Map());
  /** Add a route is open in place of the list (mockup routes, Frames 2 and 4). */
  adding = $state(false);
  // eslint-disable-next-line svelte/prefer-svelte-reactivity -- replaced whole at each add, never changed in place
  sameSiteAsHub = $state.raw<ReadonlySet<string>>(new Set());
  removalNote = $state('');
  removalRouteId = $state<string | null>(null);
  readonly removing = new SvelteSet<string>();
  readonly pendingRemovals = new SvelteMap<string, { readonly name: string; readonly submitted: boolean }>();
  #generation = 0;

  /** `hosted`: the hub is hosted by Anima.ing, so it has no streams (OD-HOST-47). */
  constructor(
    private readonly calls: RouteCalls,
    readonly hosted: boolean,
    // eslint-disable-next-line svelte/prefer-svelte-reactivity -- the clock: read once at each call, never kept
    private readonly now: () => Date = () => new Date(),
  ) {}

  get shown(): ApplicationRoute | null {
    return this.routes.find((route) => route.id === this.selected) ?? null;
  }

  get viewRoutes(): readonly ApplicationRoute[] {
    switch (this.view) {
      case 'routes': return this.routes;
      case 'redirects': return this.routes.filter((route) => route.kind === 'REDIRECT');
      case 'certificates': return this.routes.filter((route) => !isStream(route.kind));
    }
  }

  get visible(): ApplicationRoute[] {
    return filtered(this.viewRoutes, this.filter, this.now()).filter((route) =>
      (!this.machine || (route.kind !== 'REDIRECT' && route.deviceId === this.machine)) && matches(this.search, route.name));
  }

  get counts(): Record<RouteFilter, number> {
    return filterCounts(this.viewRoutes, this.now());
  }

  async load(keepInventory = false): Promise<void> {
    const generation = ++this.#generation;
    // A late removal receipt must not tear down an unrelated inspector or search field.
    const before = this.routes;
    const background = this.status === 'ready' && (keepInventory || (this.problem !== '' && this.pendingRemovals.size > 0));
    if (!background) this.status = 'loading';
    const result = await this.calls.list();
    if (generation !== this.#generation) return;
    this.olderHub = !result.ok && result.error.code === 'unserved';
    if (!result.ok) {
      this.#readFailed(result.error, background);
      return;
    }
    let incoming = result.value.routes;
    if (before !== this.routes) {
      // Keep additions acknowledged after this request began, until the next fresh inventory.
      const known = new SvelteSet([...before, ...incoming].map(row => row.id));
      incoming = [...incoming, ...this.routes.filter(row => !known.has(row.id))];
    }
    this.routes = reconcileRows(this.routes, incoming, (row) => row.id);
    this.#observeRemovals(result.value.routes);
    this.deviceNames = result.value.deviceNames;
    if (!this.machines.some((machine) => machine.id === this.machine)) this.machine = '';
    this.problem = '';
    this.status = 'ready';
    this.readAt = Date.now();
  }

  #readFailed(error: HubError, background: boolean): void {
    this.problem = error.message;
    if (background && this.pendingRemovals.size > 0 && (error.code === 'unreachable' || error.code === 'UNAVAILABLE')) {
      this.removalNote = 'Could not verify the removal. Showing the last inventory. Select Refresh to check again.';
      return;
    }
    if (this.pendingRemovals.size > 0) this.removalNote = 'Refresh the routes to verify the removal.';
    this.status = 'failed';
  }

  async open(): Promise<void> {
    if (this.status === 'idle') await this.load();
  }

  select(id: string | null): void {
    this.selected = id;
  }

  /** The hub kept a new route: it opens, with the warning of SF-227 when the name shares a domain with the hub. */
  added({ route, sameSiteAsHub }: Added): void {
    this.routes = [...this.routes.filter((each) => each.id !== route.id), route];
    if (sameSiteAsHub) this.sameSiteAsHub = new Set([...this.sameSiteAsHub, route.id]); // eslint-disable-line svelte/prefer-svelte-reactivity -- replaced whole, never changed in place
    this.adding = false;
    this.selected = route.id;
  }

  async check(id: string): Promise<void> {
    if (this.checking.has(id)) return;
    this.checking = new Set([...this.checking, id]); // eslint-disable-line svelte/prefer-svelte-reactivity -- replaced whole, never changed in place
    const result = await this.calls.check(id);
    this.checking = new Set([...this.checking].filter((each) => each !== id)); // eslint-disable-line svelte/prefer-svelte-reactivity -- replaced whole, never changed in place
    const problems = [...this.checkProblems].filter(([each]) => each !== id);
    if (result.ok) this.routes = this.routes.map((route) => (route.id === id ? result.value : route));
    else if (isNotLinux(result.error)) this.notLinux = true;
    else problems.push([id, result.error.message]);
    this.checkProblems = new Map(problems); // eslint-disable-line svelte/prefer-svelte-reactivity -- replaced whole, never changed in place
  }

  async checkAll(): Promise<void> {
    for (const route of this.routes) {
      if (this.notLinux) return;
      await this.check(route.id);
    }
  }

  async remove(id: string): Promise<HubResult<string>> {
    if (this.removing.has(id) || this.pendingRemovals.has(id)) {
      return { ok: false, error: { code: 'CONFLICT', message: 'This route already has a removal in progress.' } };
    }
    this.removing.add(id);
    try {
      return await this.#remove(id);
    } finally {
      this.removing.delete(id);
    }
  }

  async #remove(id: string): Promise<HubResult<string>> {
    const route = this.routes.find((each) => each.id === id);
    const result = await this.calls.remove(id);
    if (result.ok && result.value !== id) {
      return { ok: false, error: { code: 'CONFLICT', message: 'The Hub returned a different route ID. Refresh the routes before trying again.' } };
    }
    if (result.ok || result.error.code === 'NOT_FOUND') {
      const name = route?.name ?? id;
      this.pendingRemovals.set(id, { name, submitted: result.ok });
      this.removalRouteId = id;
      this.removalNote = `Checking whether ${name} is still registered.`;
      if (this.selected === id) this.selected = null;
      await this.load(true);
    }
    return result;
  }

  #observeRemovals(routes: readonly ApplicationRoute[]): void {
    for (const [id, pending] of this.pendingRemovals) {
      this.removalRouteId = id;
      if (routes.some((route) => route.id === id)) {
        this.removalNote = `The Hub still lists ${pending.name}. Refresh the routes to check again.`;
        continue;
      }
      // The pending route can be reopened between the first read and the refresh that confirms removal.
      if (this.selected === id) this.selected = null;
      this.pendingRemovals.delete(id);
      const identity = `${pending.name} (${id})`;
      this.removalNote = pending.submitted ? `Removed the route for ${identity}.` : `The route for ${identity} was already absent.`;
    }
  }
}
