<script lang="ts">
  import { streamText } from '$lib/motion/stream/text.svelte';
  import Prose from '../../timeline/Prose.svelte';
  import { panel } from './openui';

  const { text, streaming }: { text: string; streaming: boolean } = $props();
  const revealed = streamText(() => text);
  // A finished reply never waits for the reveal. The same Prose stays, so its DOM is kept.
  const shown = $derived(streaming ? revealed.value : text);
  const view = $derived(streaming ? null : panel(text));
</script>

{#if view}
  <div class="panel">
    {#if view.kind === 'Card'}
      <h3>{view.title}</h3>
      <dl>
        {#each view.rows as row, i (i)}
          <dt>{row[0]}</dt><dd>{row[1]}</dd>
        {/each}
      </dl>
    {:else}
      <table>
        <caption>{view.title}</caption>
        <thead><tr>{#each view.rows[0] ?? [] as label, i (i)}<th scope="col">{label}</th>{/each}</tr></thead>
        <tbody>
          {#each view.rows.slice(1) as row, i (i)}
            <tr>{#each row as cell, j (j)}<td>{cell}</td>{/each}</tr>
          {/each}
        </tbody>
      </table>
    {/if}
  </div>
{:else}
  <Prose text={shown} {streaming} />
{/if}

<style>
  .panel {
    overflow-x: auto;
    border: var(--border-thin) solid var(--border-subtle);
    border-radius: var(--radius-lg);
    background: var(--surface-raised);
    overflow-wrap: anywhere;
  }

  h3, caption {
    margin: 0;
    padding: var(--space-3);
    font-size: var(--text-md);
    font-weight: var(--weight-medium);
    text-align: start;
  }

  dl {
    display: grid;
    grid-template-columns: minmax(0, 1fr) minmax(0, 2fr);
    margin: 0;
  }

  table {
    inline-size: 100%;
    border-collapse: collapse;
  }

  dt, dd, th, td {
    margin: 0;
    padding: var(--space-2) var(--space-3);
    border-block-start: var(--border-thin) solid var(--border-subtle);
    text-align: start;
    vertical-align: top;
  }

  dt, th {
    color: var(--text-secondary);
    font-weight: var(--weight-medium);
  }
</style>
