<script lang="ts">
  import { resolve } from '$app/paths';
  import Input from '$lib/forms/input/Input.svelte';
  import { formatSpeed } from '$lib/metrics/units';
  import Segmented from '$lib/forms/segmented/Segmented.svelte';
  import FitBadge from './FitBadge.svelte';
  import { capabilityWords, factsLine, runs } from './fit';
  import PublisherMark from './PublisherMark.svelte';
  import type { LibraryStore } from './store.svelte';

  /**
   * The models of the library (SEL-005), as the model lists of Unsloth Studio and LM Studio show them: the mark of the
   * publisher, the name, the parameters and the context, the capability tags (LIBM-008), and the best fit of any variant
   * on any machine (FIT-005). Frame 9 of the hosting mockup.
   */
  const { store, onopen, opened }: { opened: boolean; store: LibraryStore; onopen: (name: string) => void } = $props();
  const fitting = $derived(store.models.filter((model) => store.fitsOf(model.name).some(runs)).length);
  let filter = $state<'all' | 'fits'>('all');
</script>

<section class="pane" aria-label="The models of the library">
  <div class="summary">
    <span><b>{store.models.length}</b> {store.models.length === 1 ? 'model' : 'models'}</span>
    <span><b>{fitting}</b> with a fitting variant</span>
    <a href={resolve('/hosting/hugging-face')}>Hugging Face →</a>
  </div>
  <div class="tools">
    <Input type="search" icon="carbon:search" placeholder="Find a model or variant" aria-label="Search library" bind:value={store.query} />
    <Segmented
      label="Show"
      reflow
      size="sm"
      options={[{ value: 'all', label: 'All', count: store.models.length }, { value: 'fits', label: store.deviceId === undefined ? 'Fits a machine' : 'Fits here', count: fitting }]}
      bind:value={filter}
      onchange={(value) => { store.onlyFitting = value === 'fits'; }}
    />
  </div>
  <div class="columns" aria-hidden="true"><span>Model</span><span>Variants</span><span>Best fit</span></div>
  <ul>
    {#each store.results as model (model.name)}
      {@const best = store.best(model.name)}
      {@const speed = best?.speed ?? model.variants[0]?.referenceSpeed}
      <li>
        <button type="button" class:on={opened && model.name === store.selected} aria-current={opened && model.name === store.selected || undefined} onclick={() => { onopen(model.name); }}>
          <span class="mark" aria-hidden="true"><PublisherMark {model} /></span>
          <span class="name">{model.name}</span>
          <span class="variants-count">{model.variants.length}</span>
          <span class="estimate"><FitBadge fit={best} /></span>
          <span class="facts" title={speed?.basis}>{factsLine(model)}{#if speed} · {formatSpeed(speed)}{#if best?.speed} on {best.place.name}{/if}{/if}</span>
          {#if model.capabilities.length > 0}
            <span class="chips">{#each model.capabilities as capability (capability)}<span class="chip">{capabilityWords(capability)}</span>{/each}</span>
          {/if}
        </button>
      </li>
    {:else}
      <li class="empty" role="status">{store.query.trim() ? 'No models match this search and filter.' : 'No matching fit estimates.'}</li>
    {/each}
  </ul>
</section>

<style>
  .pane {
    display: flex;
    flex-direction: column;
    min-block-size: 0;
    overflow: hidden;
    container-type: inline-size;
  }

  .summary { display: flex; flex-wrap: wrap; gap: var(--space-3); color: var(--text-secondary); font-size: var(--text-sm); }
  b { color: var(--text); font-size: var(--text-md); }
  a { margin-inline-start: auto; padding: var(--space-1); color: var(--accent); text-underline-offset: var(--space-1); }
  .empty { padding: var(--space-4); font-size: var(--text-sm); color: var(--text-secondary); }
  a:focus-visible {
    outline: var(--border-focus) solid var(--focus-ring);
    outline-offset: calc(-1 * var(--border-focus));
  }
  @media (max-width: 767.98px), (pointer: coarse) {
    .summary { align-items: center; }
    .summary a { display: inline-flex; box-sizing: border-box; align-items: center; min-block-size: var(--target-min-touch); }
  }
  .tools {
    display: grid;
    gap: var(--space-3);
    padding-block: var(--space-3);
  }

  ul {
    margin: 0;
    padding: 0;
    list-style: none;

  }

  button {
    display: grid;
    grid-template-columns: var(--control-md) minmax(0, 1fr) auto;
    gap: var(--space-1) var(--space-3);
    align-items: center;
    inline-size: 100%;
    padding: var(--space-3) var(--space-4);
    border: 0;
    border-block-start: var(--border-thin) solid var(--border-subtle);
    background: none;
    color: var(--text);
    font: inherit;
    font-size: var(--text-sm);
    text-align: start;
    cursor: pointer;
  }

  button:hover {
    background: var(--surface-hover);
  }

  .on,
  .on:hover {
    background: var(--accent-tint);
    box-shadow: inset var(--space-1) 0 var(--accent);
  }

  .mark {
    display: grid;
    grid-row: span 4;
    place-items: center;
    align-self: start;
    inline-size: var(--control-md);
    block-size: var(--control-md);
    border-radius: var(--radius-md);
    background: var(--accent-tint);
    color: var(--accent);
    font-weight: var(--weight-medium);
  }

  .name {
    overflow-wrap: anywhere;
    font-family: var(--font-mono);
    font-weight: var(--weight-medium);
    grid-column: 2 / -1;
  }

  .estimate { grid-column: 2 / -1; }

  .facts,
  .chips {
    grid-column: 2 / -1;
  }

  .facts {
    color: var(--text-secondary);
  }

  .chips {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-1);
  }

  .chip {
    padding-inline: var(--space-2);
    border-radius: var(--radius-sm);
    background: var(--surface-base);
    color: var(--text-secondary);
    font-size: var(--text-xs);
  }
  button:focus-visible { outline: var(--border-focus) solid var(--focus-ring); outline-offset: calc(-1 * var(--border-focus)); }
  .columns, .variants-count { display: none; }
  @container (min-width: 37rem) {
    .tools { grid-template-columns: 1fr minmax(12rem, 17rem); align-items: center; }
    .tools :global(.segmented) { grid-column: 1; grid-row: 1; justify-self: start; }
    .columns {
      display: grid;
      align-items: center;
      grid-template-columns: minmax(0, 1fr) 4rem 8rem;
      gap: var(--space-3);
      padding: var(--space-2) var(--space-4);
      color: var(--text-secondary);
      font-size: var(--text-sm);
    }
    button { grid-template-columns: var(--control-md) minmax(0, 1fr) 4rem 8rem; }
    .name, .facts, .chips { grid-column: 2; }
    .variants-count { display: block; grid-column: 3; grid-row: 1 / 4; }
    .estimate { grid-column: 4; justify-self: start; grid-row: 1 / 4; }
    .mark { align-self: center; }
  }
</style>
