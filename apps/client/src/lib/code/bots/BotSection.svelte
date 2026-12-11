<script lang="ts">
  import CodeIcon from '../icons/CodeIcon.svelte';
  import Menu from '../kit/Menu.svelte';
  import type { MenuEntry } from '../kit/menu';
  import { botsState } from './context';
  import BotForm from './form/BotForm.svelte';
  import ImportSheet from './import/ImportSheet.svelte';
  import { botOrder, botRow } from './row';

  const bots = botsState();
  // The read of the bots is optional: a page with no hub shows no section Bots (THR-278).
  $effect(() => bots?.watch());
  /** Each way to make a bot (THR-292, THR-293). No catalogue of templates exists yet: an Anima bot file takes its place. */
  const MAKE: readonly MenuEntry[] = [
    { kind: 'choice', id: 'scratch', label: 'Start from scratch', icon: 'plus' },
    { kind: 'line' },
    { kind: 'choice', id: 'file', label: 'Open a bot file…', icon: 'file-text' },
    { kind: 'choice', id: 'link', label: 'From a link…', icon: 'link' },
    { kind: 'choice', id: 'apps', label: 'Import from another app…', icon: 'download' },
  ];

  function make(id: string): void {
    if (bots === undefined) return;
    if (id === 'scratch') bots.editing = 'new';
    else if (id === 'file' || id === 'link' || id === 'apps') bots.importing = id;
  }
  const rows = $derived(bots === undefined ? [] : botOrder(bots.list).map((bot) => botRow(bot, { now: bots.moment, zone: bots.zone, nodes: bots.nodes })));
</script>

<!-- The section Bots of the inbox (THR-278; mockup code-bots version 6): between Needs you and the dock. -->
{#if bots !== undefined && bots.loaded}
  <li class="heading">
    <span>Bots</span>
    <span class="add"><Menu label="New bot" face={{ icon: 'plus' }} entries={MAKE} onChoose={make} side={{ side: 'below', align: 'end' }} /></span>
    <!-- The form and the import show over the page (they move to the body), so they open from here on each size. -->
    <BotForm {bots} />
    <ImportSheet {bots} />
  </li>
  {#each rows as row (row.id)}
    <li class="bot" class:open={bots.chosen === row.id} class:quiet={row.quiet}>
      <button type="button" class="main" aria-current={bots.chosen === row.id ? 'true' : undefined} onclick={() => bots.open(row.id)}>
        <span class="mark"><CodeIcon name="bot" /></span>
        <span class="one">
          <span class="name">{row.name}</span>
          <span class="end" class:attention={row.attention} class:working={row.end.kind === 'working'}>
            {#if row.end.kind === 'working'}<CodeIcon name="loader-circle" /><span>{row.end.count}</span><span class="spoken">workers</span>{:else}{row.end.text}{/if}
          </span>
        </span>
        <span class="two">{row.line}</span>
      </button>
    </li>
  {/each}
  {#if bots.problem !== null && bots.list.length === 0}<li class="problem" role="status">The bots are not read: {bots.problem}</li>{/if}
{/if}

<style>
  li {
    list-style: none;
  }

  .heading {
    display: flex;
    align-items: center;
    padding: var(--space-2) var(--space-2) var(--space-1);
    color: var(--code-quiet-text);
    font-size: var(--code-text-meta);
    font-weight: var(--weight-medium);
  }

  .add {
    display: inline-flex;
    margin-inline-start: auto;
  }

  .main:focus-visible {
    outline: none;
    box-shadow: inset 0 0 0 var(--border-focus) var(--focus-ring);
  }

  .bot {
    padding-block: var(--border-focus);
  }

  .main {
    display: grid;
    grid-template-columns: var(--icon-sm) minmax(0, 1fr);
    column-gap: calc(var(--space-1) * 1.5);
    align-items: center;
    inline-size: 100%;
    margin: 0;
    padding: var(--code-card-pad-block) var(--code-row-pad-inline);
    border: 0;
    border-radius: var(--radius-md);
    background: transparent;
    color: var(--text);
    font: inherit;
    text-align: start;
    cursor: pointer;
  }

  .bot:hover .main {
    background: var(--surface-hover);
  }

  .open .main {
    background: var(--surface-selected);
  }

  .mark {
    display: inline-flex;
    grid-row: 1 / 3;
    align-self: start;
    block-size: var(--space-5);
    align-items: center;
    color: var(--code-quiet-text);
  }

  .one,
  .two {
    display: flex;
    align-items: center;
    gap: calc(var(--space-1) * 1.5);
    min-inline-size: 0;
  }

  .one {
    block-size: var(--space-5);
    font-size: var(--code-text-body);
  }

  .quiet .name {
    color: var(--text-secondary);
  }

  .name,
  .two {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .two {
    grid-column: 2;
    color: var(--code-quiet-text);
    font-size: var(--code-text-meta);
  }

  .end {
    display: inline-flex;
    flex: none;
    gap: var(--space-1);
    align-items: center;
    margin-inline-start: auto;
    color: var(--code-quiet-text);
    font-size: var(--code-text-meta);
    font-variant-numeric: tabular-nums;
  }

  .end.working {
    color: var(--accent);
  }

  .end.attention {
    color: var(--status-warning-text);
  }

  .spoken {
    position: absolute;
    inline-size: 1px;
    block-size: 1px;
    overflow: hidden;
    clip-path: inset(50%);
    white-space: nowrap;
  }

  .problem {
    padding: var(--space-1) var(--space-2);
    color: var(--status-down-text);
    font-size: var(--code-text-meta);
  }
</style>
