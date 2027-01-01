<script lang="ts">
  import { tick, type ComponentProps } from 'svelte';
  import BrandMark from '$lib/brands/BrandMark.svelte';
  import FormButton from '$lib/forms/FormButton.svelte';
  import Input from '$lib/forms/input/Input.svelte';
  import Modal from '$lib/forms/modal/Modal.svelte';
  import { focusableIn } from '$lib/forms/modal/focus';
  import Icon from '$lib/icons/Icon.svelte';
  import { phoneLayout } from '$lib/nav/phone/layout.svelte';
  import type { LinkOpening } from '$lib/sources/connect/browser';
  import type { IntegrationsState } from '../integrations.svelte';
  import { type Group, GROUP_ICONS, grouped, type Integration, shownRows } from '../list';
  import ConnectStep from './ConnectStep.svelte';
  import Tile from './Tile.svelte';
  import type { Begun } from './ways';

  interface Props {
    integrations: IntegrationsState;
    group: Group;
    /** The integration that the person connects now; undefined for the choice. */
    row: Integration | undefined;
    begun: Begun;
    also: ComponentProps<typeof ConnectStep>['also'];
    opener?: (() => LinkOpening) | undefined;
    ongroup: (group: Group) => void;
    onpick: (row: Integration) => void;
    onback: () => void;
    onclose: () => void;
    /** What takes the focus when the dialog closes; undefined for the control that opened it. */
    returnTo: () => HTMLElement | undefined;
    onconnected: (account?: string) => void;
  }

  const { integrations, group, row, begun, also, opener, ongroup, onpick, onback, onclose, returnTo, onconnected }: Props = $props();
  let query = $state('');
  let body: HTMLElement | undefined = $state();
  const groups = $derived(grouped(integrations.rows));
  const phone = $derived(phoneLayout());
  const searching = $derived(query.trim() !== '');
  const found = $derived(searching ? grouped(shownRows(integrations.rows, 'all', query)) : groups.filter((each) => each.group === group));

  // The tile that the person pressed is gone, so the focus goes to the first thing to do; a field that took it keeps it.
  $effect(() => {
    if (row === undefined) return;
    void tick().then(() => {
      if (body === undefined || body.contains(document.activeElement)) return;
      (body.querySelector<HTMLElement>('input:not([type="checkbox"], [type="file"])') ?? focusableIn(body)[0])?.focus({ preventScroll: true });
    });
  });
</script>

{#snippet search()}
  <span class="search"><Input type="search" icon="carbon:search" aria-label="Search all integrations" placeholder="Search" bind:value={query} /></span>
{/snippet}
{#snippet back()}
  <FormButton tone="ghost" size="sm" icon="carbon:arrow-left" onclick={onback}>All integrations</FormButton>
{/snippet}

<!-- A press beside the dialog must not end a sign-in that runs. -->
<Modal
  open
  reflow
  dismissible
  title={row === undefined ? 'Add an integration' : `Connect ${row.name}`}
  size={phone ? 'screen' : 'content'}
  solid={phone}
  width={row === undefined ? 14 : 10}
  closeOnScrim={row === undefined}
  headerActions={row !== undefined ? back : phone ? undefined : search}
  {returnTo}
  onClose={onclose}
>
  {#if row !== undefined}
    <div class="step" bind:this={body}>
      {#if row.id !== 'source-dawarich' && !phone}<BrandMark mark={row.mark} />{/if}
      {#key row.id}<div class="way"><ConnectStep {integrations} {row} {begun} {also} {opener} {onconnected} /></div>{/key}
    </div>
  {:else}
    <div class="choice">
      {#if phone}{@render search()}{/if}
      <nav aria-label="Kinds of integration">
        {#each groups as each (each.group)}
          <button type="button" aria-current={!searching && each.group === group ? 'true' : undefined} onclick={() => { query = ''; ongroup(each.group); }}>
            <Icon name={GROUP_ICONS[each.group]} size="sm" /><span>{each.group}</span><small>{each.rows.length}</small>
          </button>
        {/each}
      </nav>
      <div class="found">
        {#each found as each (each.group)}
          {#if searching}<h3>{each.group}</h3>{/if}
          <div class="tiles">{#each each.rows as one (one.id)}<Tile row={one} providers={integrations.providers} {onpick} />{/each}</div>
        {:else}
          <p role="status">Nothing has this name.</p>
        {/each}
      </div>
    </div>
  {/if}
</Modal>

<style>
  .search {
    display: grid;
    inline-size: calc(var(--space-16) * 3.5);
    max-inline-size: 100%;
  }

  .choice {
    display: grid;
    grid-template-columns: calc(var(--space-16) * 3) minmax(0, 1fr);
    gap: var(--space-5);
    min-block-size: min(calc(var(--space-16) * 6), 60dvh);
  }

  nav {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
  }

  nav button {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    min-block-size: var(--control-lg);
    padding-inline: var(--space-3);
    border: 0;
    border-radius: var(--radius-control);
    background: none;
    color: var(--text-secondary);
    font: inherit;
    text-align: start;
    cursor: pointer;
  }

  nav button:hover {
    background: var(--surface-hover);
  }

  nav button[aria-current='true'] {
    background: var(--surface-selected);
    color: var(--accent);
    font-weight: var(--weight-medium);
  }

  nav button:focus-visible {
    outline: var(--border-focus) solid var(--focus-ring);
    outline-offset: calc(-1 * var(--border-focus));
  }

  nav small {
    margin-inline-start: auto;
    font-size: var(--text-sm);
    font-weight: var(--weight-regular);
  }

  .found,
  .step {
    display: grid;
    gap: var(--space-3);
    align-content: start;
    min-inline-size: 0;
  }

  .way {
    min-inline-size: 0;
  }

  .step {
    grid-template-columns: auto minmax(0, 1fr);
    gap: var(--space-4);
    padding-block-end: var(--space-2);
  }

  .way:only-child {
    grid-column: 1 / -1;
  }

  .tiles {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(min(100%, calc(var(--space-16) * 3.5)), 1fr));
    gap: var(--space-2);
  }

  h3,
  p {
    margin: 0;
    color: var(--text-secondary);
    font-size: var(--text-sm);
    font-weight: var(--weight-medium);
  }

  @media (max-width: 767.98px) {
    .search {
      inline-size: 100%;
    }

    .step {
      grid-template-columns: minmax(0, 1fr);
    }

    .choice {
      grid-template-columns: minmax(0, 1fr);
      grid-template-rows: auto auto 1fr;
      gap: var(--space-3);
    }

    nav {
      flex-direction: row;
      overflow-x: auto;
    }

    nav button {
      flex: none;
      min-block-size: var(--target-min-touch);
    }

    nav :global(.icon) {
      display: none;
    }
  }
</style>
