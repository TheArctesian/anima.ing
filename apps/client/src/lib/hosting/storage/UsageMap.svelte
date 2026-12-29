<script lang="ts">
  import { areas, series } from './area';
  import type { VolumeGroup, VolumeRow } from './volumes';

  const { group, selected, select }: {
    group: VolumeGroup;
    selected?: string;
    select: (row: VolumeRow) => void;
  } = $props();
  const map = $derived(areas(group.rows));
</script>

{#snippet tile(entry: typeof map.shown[number])}
  {@const row = entry.row}
  <button type="button" aria-pressed={selected === row.key} onclick={() => select(row)}
    aria-label="Inspect {row.name} on {group.name}, {entry.size}" style:--series="var(--{series(row)})">
    <span>{row.name}</span>
    <strong>{entry.size}</strong>
    <small>{row.image ? 'Image · unique' : 'Volume'} · {row.unused ? 'Not used' : row.usedBy}</small>
  </button>
{/snippet}

{#if map.shown[0]}
  <div class="chart" role="group" aria-label="Storage by size on {group.name}">
    <div class="tiles" style:--first={map.first * 100 + '%'}>
      {@render tile(map.shown[0])}
      {#if map.shown.length > 1}
        <div class="stack">
          {#each map.shown.slice(1) as entry (entry.row.key)}
            <div class="box" style:flex-grow={entry.bytes}>{@render tile(entry)}</div>
          {/each}
        </div>
      {/if}
    </div>
    <p>{map.more ? 'Largest four · ' : ''}Volume sizes and unique image layers · Small items enlarged</p>
  </div>
{/if}

<style>
  .chart { container-type: inline-size; }
  .tiles, .stack { display: flex; gap: var(--space-1); }
  .tiles { margin-block-start: var(--space-3); block-size: clamp(15rem, 42cqi, 21rem); }
  .tiles > button { flex: 1 0 var(--first); }
  .stack { flex: 1 1 auto; inline-size: 100%; flex-direction: column; min-inline-size: 0; }
  .box { display: grid; min-block-size: 3.5rem; flex-basis: 0; container-type: size; }
  button {
    display: flex;
    flex-direction: column;
    align-items: start;
    text-align: start;
    justify-content: space-between;
    min-inline-size: 0;
    gap: var(--space-1);
    padding: var(--space-3);
    background: var(--graphite-dark-sunken);
    position: relative;
    isolation: isolate;
    color: var(--graphite-white);
    font: inherit;
    border: 0;
    border-radius: var(--radius-sm);
    cursor: pointer;
    /* Keep touch feedback on the tile so it cannot paint over the inspector. */
    -webkit-tap-highlight-color: transparent;
  }
  button::before {
    content: '';
    position: absolute;
    inset: 0;
    border-radius: inherit;
    background: var(--series);
    opacity: var(--opacity-disabled);
  }
  button:is(:active, :hover, [aria-pressed='true'], :focus-visible) {
    outline: var(--border-focus) solid var(--text);
    outline-offset: var(--border-thin);
  }
  span, small, strong { position: relative; max-inline-size: 100%; overflow: hidden; white-space: nowrap; text-overflow: ellipsis; }
  span { font-weight: var(--weight-medium); }
  strong { font-size: var(--text-xl); font-variant-numeric: tabular-nums; }
  p { color: var(--text-secondary); font-size: var(--text-xs); margin-block: var(--space-2) 0; }
  @container (max-height: 7rem) {
    small { display: none; }
    .box button { padding: var(--space-1) var(--space-2); justify-content: center; }
    .box strong { font-size: var(--text-sm); }
  }
  @container (max-width: 27rem) {
    button { padding-inline: var(--space-2); }
    strong { font-size: var(--text-md); }
  }
</style>
