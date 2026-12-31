<script lang="ts">
  import BrandMark from '$lib/brands/BrandMark.svelte';
  import { grouped, type Integration } from './list';
  import StandingMark from './StandingMark.svelte';

  interface Props {
    rows: readonly Integration[];
    /** The row whose detail shows. */
    current: string | undefined;
    onchoose: (id: string) => void;
  }

  const { rows, current, onchoose }: Props = $props();
  const id = $props.id();
</script>

{#each grouped(rows) as { group, rows: members }, index (group)}
  <h3 id="{id}-{index}">{group}</h3>
  <ul aria-labelledby="{id}-{index}">
    {#each members as row (row.id)}
      <li>
        <button type="button" data-integration={row.id} aria-current={row.id === current ? 'true' : undefined} onclick={() => { onchoose(row.id); }}>
          <BrandMark mark={row.mark} size="sm" />
          <span class="words"><span class="name">{row.name}</span><span class="line">{row.line}</span></span>
          <StandingMark standing={row.standing} action />
        </button>
      </li>
    {/each}
  </ul>
{:else}
  <p>No integration fits.</p>
{/each}

<style>
  h3 {
    margin: 0;
    padding: var(--space-3) var(--space-4) var(--space-1);
    color: var(--text-secondary);
    font-size: var(--text-sm);
    font-weight: var(--weight-medium);
  }

  ul + h3 {
    border-block-start: var(--border-thin) solid var(--border-subtle);
  }

  ul {
    margin: 0;
    padding: 0 var(--space-2) var(--space-2);
    list-style: none;
  }

  button {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    inline-size: 100%;
    min-block-size: var(--space-12);
    padding: var(--space-1) var(--space-2);
    border: 0;
    border-radius: var(--radius-control);
    background: none;
    color: var(--text);
    font: inherit;
    text-align: start;
    cursor: pointer;
    transition: background-color var(--duration-fast) var(--ease-enter);
  }

  button:hover {
    background: var(--surface-hover);
  }

  button[aria-current='true'] {
    background: var(--surface-selected);
  }

  /* Narrow, no detail shows beside the list, so no row is the open one. */
  @container integrations (max-inline-size: 44rem) {
    button[aria-current='true']:not(:hover) {
      background: none;
    }
  }

  button:focus-visible {
    outline: var(--border-focus) solid var(--focus-ring);
    outline-offset: calc(-1 * var(--border-focus));
  }

  .words {
    display: flex;
    flex: 1;
    flex-direction: column;
    min-inline-size: 0;
    line-height: var(--leading-tight);
  }

  @container integrations (max-inline-size: 24rem) {
    button {
      display: grid;
      grid-template-columns: auto minmax(0, 1fr);
      row-gap: var(--space-1);
    }

    .words { grid-column: 2; }
    button > :global(:first-child) { grid-row: 1 / span 2; }
  }

  @container integrations (max-inline-size: 12rem) {
    ul { padding-inline: 0; }
    h3 { padding-inline: var(--space-2); }

    button {
      display: flex;
      flex-direction: column;
      align-items: start;
      padding: var(--space-2);
    }

    .words { max-inline-size: 100%; }
    button .line { white-space: normal; overflow-wrap: anywhere; }
  }

  .name {
    overflow-wrap: anywhere;
    font-size: var(--text-md);
  }

  .line {
    overflow: hidden;
    color: var(--text-secondary);
    font-size: var(--text-sm);
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  p {
    margin: 0;
    padding: var(--space-4);
    color: var(--text-secondary);
    font-size: var(--text-sm);
  }
</style>
