<script lang="ts">
  import { branches } from '../launch/targets';
  import CodeIcon from '../../icons/CodeIcon.svelte';
  import { SvelteMap } from 'svelte/reactivity';
  import { programName } from '$lib/agent-threads/thread';
  import { playHaptic } from '$lib/desktop/haptics/haptics';
  import type { StartTarget } from '../api';

  const { targets, machines, selected, choose, disabled }: {
    targets: readonly StartTarget[];
    machines: ReadonlyMap<string, string>;
    selected: StartTarget | null;
    choose: (target: StartTarget, pointer: boolean) => void;
    disabled: boolean;
  } = $props();
  let query = $state('');
  let field: HTMLInputElement;
  let path = $state<string | null>(null);
  const browsing = $derived(path !== null && !query.trim());
  const groups = $derived.by(() => {
    const result = new SvelteMap<string, StartTarget[]>();
    const terms = query.toLocaleLowerCase().trim().split(/\s+/);
    for (const target of targets) {
      const name = machines.get(target.device) ?? target.device;
      const label = [name, target.folder, programName(target.program)].join(' ').toLocaleLowerCase();
      if (!terms.every((term) => label.includes(term))) continue;
      const rows = result.get(target.device) ?? [];
      rows.push(target);
      result.set(target.device, rows);
    }
    return result;
  });

  function followKeyboard(input: HTMLInputElement) {
    const area = window.visualViewport;
    const reveal = () => requestAnimationFrame(() => {
      if (document.activeElement === input && document.documentElement.hasAttribute('data-keyboard')) {
        input.scrollIntoView({ block: 'start', behavior: 'instant' });
      }
    });
    area?.addEventListener('resize', reveal);
    return () => area?.removeEventListener('resize', reveal);
  }
</script>

<div class="search">
  <CodeIcon name="search" size="md" />
  <input bind:this={field} {@attach followKeyboard} aria-label="Find a project" type="search" bind:value={query} placeholder="Find a project" />
  {#if query}
    <button type="button" class="clear" aria-label="Clear project search" onclick={() => {
      query = '';
      field.focus();
    }}><CodeIcon name="x" /></button>
  {/if}
</div>
{#if !query.trim()}
  <div class="browse">
    <button type="button" {disabled} onclick={() => { path = browsing ? null : ''; }}>{browsing ? 'Show all projects' : 'Browse folders'}</button>
    {#if browsing && path}
      <button type="button" {disabled} onclick={() => { path = path?.slice(0, path.lastIndexOf('/')) ?? ''; }}>Up one folder</button>
      <span dir="auto">{path}</span>
    {/if}
  </div>
{/if}
<div class="targets" data-project-targets>
  {#each groups as [device, rows] (device)}
    {@const folders = browsing ? branches(rows, path ?? '') : []}
    {@const matches = browsing ? rows.filter((row) => row.folder === path) : rows}
    {#if folders.length || matches.length}
    <div class="machine" role="group" aria-label={machines.get(device) ?? device}>
      <div class="name"><CodeIcon name="laptop" size="md" />{machines.get(device) ?? device}</div>
      {#each folders as folder (folder)}
        <button type="button" {disabled} aria-label={folder.slice(folder.lastIndexOf('/') + 1)} onclick={() => { path = folder; }}>
          <span>{folder.slice(folder.lastIndexOf('/') + 1)}</span><span aria-hidden="true">›</span>
        </button>
      {/each}
      {#each matches as target (target)}
        <button type="button" {disabled} aria-pressed={selected === target} onclick={(event) => {
          choose(target, event.detail > 0);
          playHaptic('selection');
        }}>
          <span>{#each target.folder.split('/') as segment, i (i)}{#if i > 0}/<wbr />{/if}{segment}{/each}</span>
          <small>{programName(target.program)}</small>
          {#if selected === target}<CodeIcon name="circle-check" size="lg" />{/if}
        </button>
      {/each}
    </div>
    {/if}
  {:else}
    <p role="status">No matches. Try another computer, folder or agent.</p>
  {/each}
</div>
{#if selected && (!groups.get(selected.device)?.includes(selected) || (browsing && path !== selected.folder))}
  <p role="status">Selected · {machines.get(selected.device) ?? selected.device} · {selected.folder} · {programName(selected.program)}</p>
{/if}

<style>
  .search, .name { display: flex; align-items: center; gap: var(--space-2); color: var(--text-secondary); }
  .search { container-type: inline-size; padding-inline: var(--space-3); border-radius: var(--space-3); background: var(--surface-sunken); }
  .search:has(.clear) { padding-inline-end: var(--space-1); }
  .search:has(input:focus) { outline: var(--border-focus) solid var(--focus-ring); }
  .search:has(input:focus) input { outline: none; }
  @container (width < 10rem) {
    .search > :global(.code-icon) { display: none; }
  }
  .clear {
    display: grid;
    place-items: center;
    flex: none;
    inline-size: var(--target-min-touch);
    block-size: var(--target-min-touch);
    padding: 0;
    border: 0;
    border-radius: var(--radius-pill);
    color: inherit;
    background: transparent;
  }
  .clear:hover { color: var(--text); background: var(--surface-hover); }
  input::-webkit-search-cancel-button { appearance: none; }
  input {
    appearance: none;
    min-inline-size: 0;
    flex: 1;
    min-block-size: var(--target-min-touch);
    background: transparent;
    color: var(--text);
    font: inherit;
    font-size: var(--text-lg);
    border: 0;
  }
  .browse { display: flex; align-items: center; flex-wrap: wrap; gap: var(--space-2); overflow-wrap: anywhere; }
  .browse button { min-block-size: var(--target-min-touch); font: inherit; color: var(--accent); background: transparent; border: 0; }
  .targets { min-inline-size: 0; container-type: inline-size; }

  /* Keep the project actions above a keyboard that overlays the layout viewport. */
  :global(:root[data-keyboard] .frame:has([data-project-targets])) {
    inset-block: var(--visual-block-start, 0px) auto;
    block-size: var(--visual-block-size, 100dvh);
    box-sizing: border-box;
    padding-block-end: 0;
  }
  input { scroll-margin-block-start: var(--space-1); }

  /* Leave the title and dismissal action outside the scrolling project list. */
  :global(.surface:has([data-project-targets]) > h2) {
    flex: none;
    padding-block-end: var(--space-1);
    min-block-size: max(var(--target-min-touch), var(--space-8));
    padding-inline-end: max(var(--target-min-touch), var(--space-8));
    overflow-wrap: anywhere;
  }

  :global(.surface:has([data-project-targets]) > [data-dismiss]) {
    min-inline-size: var(--target-min-touch);
    min-block-size: var(--target-min-touch);
    inset-inline-end: var(--space-3);
  }

  @media (max-width: 22rem) {
    :global(.frame:has([data-project-targets])) {
      padding-inline: max(var(--safe-inline-start), 2vw) max(var(--safe-inline-end), 2vw);
    }
    :global(.surface:has([data-project-targets])) { padding: var(--space-3); }
    :global(.surface:has([data-project-targets]) > [data-dismiss]) { inset-block-start: var(--space-3); }
    :global(.body:has([data-project-targets])) {
      margin-inline: calc(-1 * var(--space-3));
      padding-inline: var(--space-3);
    }
  }

  input::placeholder { color: var(--text-secondary); opacity: 1; }
  .name { overflow-wrap: anywhere; padding: var(--space-3) 0 var(--space-2); font-size: var(--text-md); font-weight: var(--weight-medium); }
  .machine button {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto;
    align-items: center;
    inline-size: 100%;
    min-block-size: var(--target-min-touch);
    gap: var(--space-1) var(--space-2);
    padding: var(--space-3);
    border-radius: var(--space-3);
    text-align: start;
    background: var(--surface-base);
    border: 0;
    color: var(--text);
    overflow-wrap: anywhere;
    font: inherit;
    font-size: var(--text-lg);
  }
  small { grid-column: 1; color: var(--text-secondary); font-size: var(--text-sm); }
  .machine button + button { margin-block-start: var(--space-1); }
  .machine button[aria-pressed="true"] { background: var(--accent-tint); }
  .machine button :global(.code-icon) { grid-area: 1 / 2 / 3; color: var(--accent); }
  /* In short landscape windows the search field and Close share the first row.
     Leave the first match actionable with the software keyboard still open. */
  @media (max-height: 28rem) and (min-width: 30rem) {
    :global(:root[data-keyboard] .surface:has([data-project-targets])) {
      padding-block: var(--space-2);
      gap: var(--space-1);
    }
    :global(:root[data-keyboard] .surface:has([data-project-targets]) > h2) {
      position: absolute;
      clip-path: inset(50%);
      inline-size: 1px;
      block-size: 1px;
      overflow: hidden;
    }
    :global(:root[data-keyboard] .surface:has([data-project-targets]) > [data-dismiss]) {
      inset-block-start: var(--space-2);
    }
    :global(:root[data-keyboard] .body:has([data-project-targets])) {
      margin-inline-end: var(--target-min-touch);
      padding-inline-end: var(--space-1);
    }
    :global(:root[data-keyboard] .code-project:has([data-project-targets])) { gap: var(--space-1); }
    :global(:root[data-keyboard]) .name { padding-block: var(--space-1); }
    :global(:root[data-keyboard]) .machine button {
      grid-template-columns: minmax(0, 1fr) auto auto;
      padding-block: var(--space-1);
    }
    :global(:root[data-keyboard]) small { grid-column: 2; }
    :global(:root[data-keyboard]) .machine button :global(.code-icon) { grid-area: 1 / 3; }
  }
  @container (width < 12rem) {
    .machine button { padding-inline: var(--space-2); }
  }
</style>
