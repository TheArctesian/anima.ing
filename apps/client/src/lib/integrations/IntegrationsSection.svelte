<script lang="ts">
  import { tick, untrack } from 'svelte';
  import { resolve } from '$app/paths';
  import { botsApi } from '$lib/code/bots/api';
  import { BotsState } from '$lib/code/bots/bots.svelte';
  import { HubSignIns } from '$lib/code/bots/runner/sign-ins.svelte';
  import { cloudApi } from '$lib/devices/own-cloud/api';
  import { OwnCloudState } from '$lib/devices/own-cloud/own-cloud.svelte';
  import { useExtensions } from '$lib/extensions/store.svelte';
  import FormButton from '$lib/forms/FormButton.svelte';
  import Input from '$lib/forms/input/Input.svelte';
  import Segmented from '$lib/forms/segmented/Segmented.svelte';
  import { useHub } from '$lib/hub/context';
  import { ReadingAccounts } from '$lib/library/accounts/reading.svelte';
  import { sourcesApi } from '$lib/sources/api';
  import type { LinkOpening } from '$lib/sources/connect/browser';
  import { SourcesStore } from '$lib/sources/store.svelte';
  import IntegrationDetail from './IntegrationDetail.svelte';
  import IntegrationList from './IntegrationList.svelte';
  import { IntegrationsState } from './integrations.svelte';
  import { type Filter, fits, shownRows } from './list';

  interface Props {
    /** The integration that the address of the page names (ITG-010). */
    asked?: string | null;
    /** False while its page or its category is out of sight. Each return reads the hub again. */
    active?: boolean;
    /** The integration that the person opened, or null for the list, for the address of the page. */
    onopen?: (id: string | null) => void;
    now?: () => Date;
    opener?: () => LinkOpening;
  }

  const { asked = null, active = true, onopen, now, opener }: Props = $props();
  const extensions = useExtensions();
  const library = $derived(extensions.isOn('library'));
  // The hub is fixed for the life of the section.
  const integrations = untrack(() => {
    const hub = useHub();
    const bots = new BotsState(botsApi(hub));
    const cloud = new OwnCloudState(cloudApi(hub));
    return new IntegrationsState({ bots, signIns: new HubSignIns(bots), sources: new SourcesStore(sourcesApi(hub)), cloud, reading: new ReadingAccounts(hub), library: () => library });
  });
  let filter = $state<Filter>('all');
  let query = $state('');
  /** What the person opened; null shows the first row beside the list, and the list alone in a narrow space. */
  let chosen = $state<string | null>(null);
  let panes: HTMLElement | undefined = $state();
  const rows = $derived(integrations.rows);
  const shown = $derived(shownRows(rows, filter, query));
  const open = $derived(rows.find((row) => row.id === chosen) ?? shown[0] ?? rows[0]);
  const counted = (value: Filter): number => rows.filter((row) => fits(row, value)).length;
  const filters = $derived([
    { value: 'all' as const, label: 'All', count: counted('all') },
    { value: 'connected' as const, label: 'Connected', count: counted('connected') },
    { value: 'attention' as const, label: 'Needs attention', count: counted('attention') },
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
    chosen = id;
    onopen?.(id);
    void focusOn('.detail h3');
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

<div class="integrations" class:opened={chosen !== null && open?.id === chosen}>
  <div class="tools">
    <Segmented reflow label="Show" options={filters} bind:value={filter} />
    <div class="search"><Input type="search" aria-label="Search integrations" placeholder="Search integrations" bind:value={query} /></div>
  </div>
  {#if integrations.unread.length > 0 && !integrations.loading}
    <div class="unread" role="alert">
      <div>{#each integrations.unread as { part, message } (part)}<p>Could not read {part}: {message}</p>{/each}</div>
      <FormButton size="sm" onclick={() => void integrations.load()}>Try again</FormButton>
    </div>
  {/if}
  <div class="integration-columns" bind:this={panes}>
    <div class="list" aria-busy={integrations.loading}>
      <IntegrationList rows={shown} current={open?.id} onchoose={choose} />
      <p class="elsewhere">Email, ntfy, webhooks and Apprise are in <a href={resolve('/settings#settings-notifications')}>Notifications</a>.</p>
    </div>
    {#if open !== undefined}
      <!-- Safari gives a button no focus on a click, so a press counts too. -->
      <div class="detail" role="presentation" onfocusin={keep} onpointerdown={keep}>{#key open.id}<IntegrationDetail {integrations} row={open} {active} onback={back} {now} {opener} />{/key}</div>
    {/if}
  </div>
</div>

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
    justify-content: space-between;
    gap: var(--space-3);
  }

  .search {
    display: grid;
    flex: 0 1 calc(var(--space-16) * 4);
  }

  .integration-columns {
    display: grid;
    grid-template-columns: minmax(calc(var(--space-16) * 4.5), 2fr) minmax(0, 3fr);
    gap: var(--space-4);
    align-items: start;
  }

  .list,
  .detail {
    min-inline-size: 0;
    border: var(--border-thin) solid var(--border-subtle);
    border-radius: var(--radius-panel);
    background: var(--surface-raised);
  }

  .elsewhere {
    margin: 0;
    padding: var(--space-3) var(--space-4);
    border-block-start: var(--border-thin) solid var(--border-subtle);
    color: var(--text-secondary);
    font-size: var(--text-sm);
  }

  .elsewhere a {
    color: var(--accent);
  }

  .detail {
    position: sticky;
    inset-block-start: var(--space-6);
  }

  .unread {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-3);
    padding-inline-start: var(--space-2);
    border-inline-start: var(--border-focus) solid var(--status-down);
    font-size: var(--text-sm);
  }

  .unread p {
    margin: 0;
  }

  @container integrations (max-inline-size: 44rem) {
    .integration-columns { grid-template-columns: minmax(0, 1fr); }
    .search { flex: 1 1 100%; min-inline-size: 0; }
    .detail { position: static; }

    .integrations:not(.opened) .detail,
    .opened :is(.tools, .list) { display: none; }
  }
</style>
