<script lang="ts">
  import { tick, untrack } from 'svelte';
  import { resolve } from '$app/paths';
  import { threadsStore } from '$lib/agent-threads/watch.svelte';
  import { botsApi } from '$lib/code/bots/api';
  import { BotsState } from '$lib/code/bots/bots.svelte';
  import { HubSignIns } from '$lib/code/bots/runner/sign-ins.svelte';
  import { LocalAgents } from '$lib/code/sign-in/local-agents.svelte';
  import { cloudApi } from '$lib/devices/own-cloud/api';
  import { OwnCloudState } from '$lib/devices/own-cloud/own-cloud.svelte';
  import { useExtensions } from '$lib/extensions/store.svelte';
  import ActionLink from '$lib/forms/ActionLink.svelte';
  import FormButton from '$lib/forms/FormButton.svelte';
  import Input from '$lib/forms/input/Input.svelte';
  import Segmented from '$lib/forms/segmented/Segmented.svelte';
  import { useHub } from '$lib/hub/context';
  import { ReadingAccounts } from '$lib/library/accounts/reading.svelte';
  import { sourcesApi } from '$lib/sources/api';
  import SectionLabel from '$lib/page/SectionLabel.svelte';
  import type { LinkOpening } from '$lib/sources/connect/browser';
  import { SourcesStore } from '$lib/sources/store.svelte';
  import AddDialog from './add/AddDialog.svelte';
  import { AgentAccounts } from './agents/accounts.svelte';
  import { accountsApi } from './agents/api';
  import { begin, type Begun, programOf } from './add/ways';
  import { alsoFor, exitKeyFor } from './detail/exit-key';
  import FirstUse from './FirstUse.svelte';
  import IntegrationDetail from './IntegrationDetail.svelte';
  import IntegrationList from './IntegrationList.svelte';
  import { IntegrationsState } from './integrations.svelte';
  import { type Filter, firstFilter, fits, type Group, type Integration, shownRows } from './list';

  interface Props {
    /** The id and the words of the title, which stands on one line with the controls. */
    id: string;
    title: string;
    /** The integration that the address of the page names (ITG-010). */
    asked?: string | null;
    /** False while its page or its category is out of sight. Each return reads the hub again. */
    active?: boolean;
    /** The integration that the person opened, or null for the list, for the address of the page. */
    onopen?: (id: string | null) => void;
    now?: () => Date;
    opener?: () => LinkOpening;
  }

  const { id, title, asked = null, active = true, onopen, now, opener }: Props = $props();
  const extensions = useExtensions();
  const library = $derived(extensions.isOn('library'));
  // The hub is fixed for the life of the section.
  const hub = untrack(() => useHub());
  const integrations = untrack(() => {
    const bots = new BotsState(botsApi(hub));
    const cloud = new OwnCloudState(cloudApi(hub));
    const { live } = threadsStore();
    const local = live === null ? null : new LocalAgents((action) => live.call(action));
    return new IntegrationsState({ bots, local, signIns: new HubSignIns(bots), accounts: new AgentAccounts(accountsApi(hub)), sources: new SourcesStore(sourcesApi(hub)), cloud, reading: new ReadingAccounts(hub), library: () => library });
  });
  /** Null until the person chooses one: then the page shows what is connected first. */
  let picked = $state<Filter | null>(null);
  let query = $state('');
  /** What the person opened; null shows the first row beside the list, and the list alone in a narrow space. */
  let chosen = $state<string | null>(null);
  let adding = $state.raw<{ readonly group: Group; readonly id?: string; readonly begun: Begun } | null>(null);
  /** The integration that the person connected just now. */
  let fresh = $state<string | null>(null);
  /** The cloud account of that connection. */
  let made = $state<string>();
  let panes: HTMLElement | undefined = $state();
  const rows = $derived(integrations.rows);
  const filter = $derived(picked ?? firstFilter(rows, rows.find((row) => row.id === chosen)));
  const shown = $derived(shownRows(rows, filter, query));
  const empty = $derived(!integrations.loading && chosen === null && rows.length > 0 && rows.every((row) => row.standing === 'off' || (row.kind === 'local' && row.standing === 'unknown')));
  const more = $derived(filter === 'connected' && query.trim() === '' ? rows.filter((row) => row.standing === 'off') : []);
  const none = $derived(integrations.loading ? 'Reading your integrations…' : query.trim() !== '' && filter !== 'all' && shownRows(rows, 'all', query).length > 0 ? 'Not here. Choose All to see it.' : query.trim() !== '' ? 'No integration has this name.' : filter === 'attention' ? 'Nothing needs you.' : 'Nothing is connected yet.');
  const open = $derived(rows.find((row) => row.id === chosen) ?? shown[0] ?? rows[0]);
  const counted = (value: Filter): number => rows.filter((row) => fits(row, value)).length;
  const filters = $derived([
    { value: 'connected' as const, label: 'Connected', count: counted('connected') },
    { value: 'attention' as const, label: 'Needs attention', count: counted('attention') },
    { value: 'all' as const, label: 'All', count: counted('all') },
  ]);

  $effect(() => {
    if (active) untrack(() => void integrations.load());
  });
  // The list of extensions can come after the page.
  $effect(() => {
    if (active && library && !integrations.loading && integrations.reading.list === null && integrations.reading.problem === null) untrack(() => void integrations.reading.load());
  });
  $effect(() => () => {
    integrations.stop();
  });
  $effect(() => {
    if (asked !== null) chosen = asked;
  });

  /** When the list went away for the detail, or came back, the focus goes with the person. */
  async function focusOn(selector: string): Promise<void> {
    await tick();
    const button = panes?.querySelector<HTMLElement>('.list button');
    if (button?.offsetParent === null || selector.startsWith('[')) {
      const target = panes?.querySelector<HTMLElement>(selector);
      target?.focus({ preventScroll: true });
      target?.scrollIntoView?.({ block: 'center', inline: 'nearest', behavior: 'instant' });
    }
  }

  function choose(id: string): void {
    if (id !== fresh) forget();
    chosen = id;
    onopen?.(id);
    void focusOn('.detail h3');
  }

  /** Inside the click: what starts at once must start here. A hub with no accounts holds one sign-in of an agent, so a second click shows it. */
  function pick(row: Integration): void {
    if (row.kind === 'local' || (programOf(row) !== undefined && row.standing === 'connected' && integrations.accounts === undefined)) {
      adding = null;
      choose(row.id);
    } else {
      forget();
      adding = { group: row.group, id: row.id, begun: begin(row, opener) };
    }
  }

  function forget(): void {
    fresh = null;
    made = undefined;
  }

  async function connected(row: Integration, account?: string): Promise<void> {
    made = account ?? made;
    adding = null;
    picked = null;
    query = '';
    fresh = row.id;
    chosen = row.id;
    onopen?.(row.id);
    await tick();
    wayOn()?.focus({ preventScroll: true });
  }

  /** Where the focus goes after a connection: the next useful thing, else the name of the integration. */
  function wayOn(): HTMLElement | undefined {
    if (fresh === null) return undefined;
    return panes?.querySelector<HTMLElement>('.next a') ?? panes?.querySelector<HTMLElement>('.detail h3') ?? undefined;
  }

  /** The detail that the person works in stays open when the list beside it changes: it can hold a key that they typed. */
  function keep(): void {
    if (open !== undefined) chosen = open.id;
  }

  function back(): void {
    const from = open?.id ?? '';
    chosen = null;
    onopen?.(null);
    void focusOn(`[data-integration="${from}"]`);
  }
</script>

<section class="integrations" class:opened={chosen !== null && open?.id === chosen} aria-labelledby={id} data-section={id}>
  <div class="tools">
    <SectionLabel text={title} level={2} {id} />
    {#if !empty}
      <Segmented reflow size="sm" label="Show" options={filters} value={filter} onchange={(next) => { picked = next; }} />
      <div class="search"><Input type="search" icon="carbon:search" aria-label="Search integrations" placeholder="Search" bind:value={query} /></div>
    {/if}
    <span class="add"><FormButton tone={empty ? 'secondary' : 'primary'} icon="carbon:add" onclick={() => { adding = { group: more[0]?.group ?? 'Coding agents', begun: {} }; }}>Add</FormButton></span>
  </div>
  {#if integrations.unread.length > 0 && !integrations.loading}
    <div class="unread" role="alert">
      <div>{#each integrations.unread as { part, message } (part)}<p>Could not read {part}: {message}</p>{/each}</div>
      <FormButton size="sm" onclick={() => void integrations.load()}>Try again</FormButton>
    </div>
  {/if}
  {#snippet elsewhere()}
    <div class="elsewhere">
      <p>Email, ntfy, webhooks and Apprise have their own section.</p>
      <ActionLink size="sm" icon="carbon:notification" href={resolve('/settings#settings-notifications')}>Notifications</ActionLink>
    </div>
  {/snippet}
  {#if empty}
    <div class="pane first-pane"><FirstUse {rows} providers={integrations.providers} onpick={pick} />{@render elsewhere()}</div>
  {:else}
    <div class="integration-columns" bind:this={panes}>
      <div class="list pane" aria-busy={integrations.loading}>
        <IntegrationList rows={shown} {more} {none} current={open?.id} onchoose={choose} onmore={(group) => { adding = { group, begun: {} }; }} />
        {@render elsewhere()}
      </div>
      {#if open !== undefined}
        <!-- Safari gives a button no focus on a click, so a press counts too. -->
        <div class="detail pane" role="presentation" onfocusin={keep} onpointerdown={keep}>
          {#key open.id}<IntegrationDetail {integrations} row={open} {active} fresh={fresh === open.id} startWith={fresh === open.id ? made : undefined} onback={back} onadd={() => { pick(open); }} onconnected={() => void connected(open)} {now} {opener} />{/key}
        </div>
      {/if}
    </div>
  {/if}
</section>

{#if adding !== null}
  {@const row = rows.find((each) => each.id === adding?.id)}
  <AddDialog
    {integrations}
    group={adding.group}
    {row}
    begun={adding.begun}
    also={alsoFor(exitKeyFor(row?.id, hub))}
    {opener}
    ongroup={(group) => { adding = { group, begun: {} }; }}
    onpick={pick}
    onback={() => { adding = { group: row?.group ?? 'Coding agents', begun: {} }; }}
    onclose={() => { adding = null; }}
    returnTo={wayOn}
    onconnected={(account) => { if (row !== undefined) void connected(row, account); }}
  />
{/if}

<style>
  .integrations {
    container: integrations / inline-size;
    display: flex;
    flex-direction: column;
    gap: var(--space-4);
  }

  .tools {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-3) var(--space-4);
  }

  .tools :global(h2) {
    color: var(--text);
    font-size: var(--text-lg);
    font-weight: var(--weight-medium);
  }

  .search {
    display: grid;
    flex: 0 1 calc(var(--space-16) * 4);
    margin-inline-start: auto;
  }

  .search + .add {
    margin-inline-start: 0;
  }

  .add {
    margin-inline-start: auto;
  }

  .integration-columns {
    display: grid;
    grid-template-columns: calc(var(--space-16) * 4.75) minmax(0, 1fr);
    gap: var(--space-4);
    align-items: start;
  }

  /* The two panes reach the end of the window, so a short list leaves no hole under it. */
  .pane {
    display: flex;
    flex-direction: column;
    min-inline-size: 0;
    min-block-size: calc(100dvh - var(--space-16) * 3.25);
    border: var(--border-thin) solid var(--border-subtle);
    border-radius: var(--radius-panel);
    background: var(--surface-raised);
  }

  .elsewhere {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-2) var(--space-3);
    padding: var(--space-3) var(--space-4);
    color: var(--text-secondary);
    font-size: var(--text-sm);
  }

  .first-pane .elsewhere {
    padding-inline: var(--space-6);
  }

  .elsewhere p {
    flex: 1 1 calc(var(--space-16) * 2);
    margin: 0;
  }

  .unread {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-3);
    padding: var(--space-2) var(--space-3);
    border-radius: var(--radius-control);
    background: var(--status-down-tint);
    font-size: var(--text-sm);
  }

  .unread p {
    margin: 0;
  }

  @container integrations (max-inline-size: 44rem) {
    .integration-columns { grid-template-columns: minmax(0, 1fr); }
    .tools > :global(:first-child) { flex: 1; }
    .search { order: 4; flex: 1 1 100%; min-inline-size: 0; }
    .first-pane .elsewhere { padding-inline: var(--space-4); }
    .tools :global(.segmented) { order: 3; flex: 1 1 100%; }

    .integrations:not(.opened) .detail,
    .opened :is(.tools, .list) { display: none; }
  }
</style>
