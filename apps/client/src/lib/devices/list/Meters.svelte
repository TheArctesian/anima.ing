<script lang="ts">
  import Icon from '$lib/icons/Icon.svelte';
  import type { IconName } from '$lib/icons/icons';
  import type { MetricsSource } from '$lib/hub/generated/graphql';
  import { barRow, type Bar, type BarReadings } from '$lib/metrics/bars/bars';
  import type { BatteryBar } from '$lib/metrics/battery/battery';
  import { containerRow } from '$lib/metrics/container/container';
  import { motionPreference } from '$lib/motion/preference';
  import { crossFade } from '$lib/motion/roles/transitions';

  interface Props {
    appCpu?: boolean;
    readings: BarReadings | null;
    source: MetricsSource | null | undefined;
    /** The list's form: each meter in a fixed slot of the column, its icon and word over its value (row H of the site language plan). */
    compact?: boolean;
    phone?: boolean;
    /** The list's slots, in order: a meter stands in the slot of its key, so the values of one metric make one column. */
    slots?: readonly Bar['key'][];
    /** The battery of a laptop, a phone or a tablet; `null` for a device with none (MET-032). */
    battery?: BatteryBar | null;
    /** The hub's own device: CPU and memory of its container, the memory as used of its limit, no disk (HMD-073). */
    container?: boolean;
    /** The bytes of memory in use of the container; `null` before they are known. */
    memoryBytes?: number | null;
  }

  const { appCpu = false, readings, source, compact = false, phone = false, slots = [], battery = null, container = false, memoryBytes = null }: Props = $props();
  const preference = motionPreference();
  const row = $derived(container ? containerRow(readings, source, memoryBytes) : barRow(readings, source, battery, appCpu));
  /** Carbon has no RAM or GPU icon; these are the closest (D18). */
  const ICONS: Record<Bar['key'], IconName> = {
    cpu: 'carbon:chip',
    memory: 'carbon:sim-card',
    disk: 'carbon:vmdk-disk',
    vram: 'carbon:spyre-accelerator',
    battery: 'carbon:battery-half',
  };
  const WORDS: Record<Bar['key'], string> = { cpu: 'CPU', memory: 'Memory', disk: 'Disk', vram: 'VRAM', battery: 'Battery' };

  /** The slot of a meter in the list; the hub's memory also takes the slot of the disk, which the hub has none of (HMD-072). */
  function slotOf(bar: Bar): string | undefined {
    const index = slots.indexOf(bar.key);
    if (!compact || index < 0) return undefined;
    return container && bar.key === 'memory' ? `${String(index + 1)} / span 2` : String(index + 1);
  }

  /** The battery's shape says charging or low, so neither rests on colour alone (MET-032). */
  function iconOf(bar: Bar): IconName {
    if (battery === null || bar.key !== 'battery') return ICONS[bar.key];
    return battery.charging ? 'carbon:battery-charging' : battery.low ? 'carbon:battery-low' : ICONS.battery;
  }
</script>

<!-- CPU, memory, disk and, for a device with a GPU, its memory: each an icon and a word over its value and a thin
     bar (UR-7, D18). Over 85 % the icon and value take the warning colour, and the label says so (MET-004). -->
{#if row.kind === 'empty'}
  <span class="none">{row.text}</span>
{:else}
  <span
    class="meters"
    class:compact
    class:phone
    class:container
    class:reduced={preference.reduced}
    style:grid-template-columns={compact ? `repeat(${String(slots.length)}, minmax(0, var(--usage-slot)))` : undefined}
  >
    {#each row.bars as bar (bar.key)}
      <span
        class="meter {bar.key}"
        class:degraded={bar.degraded}
        role={bar.percent === null ? undefined : 'meter'}
        aria-label={bar.percent === null ? undefined : bar.label}
        aria-valuemin={bar.percent === null ? undefined : 0}
        aria-valuemax={bar.percent === null ? undefined : 100}
        aria-valuenow={bar.percent}
        aria-valuetext={bar.percent === null ? undefined : (bar.spoken ?? (bar.degraded ? `${bar.text}, degraded` : bar.text))}
        title={bar.tooltip}
        style:grid-column={slotOf(bar)}
      >
        <span class="word"><Icon name={iconOf(bar)} size="sm" /><span class="name">{bar.key === 'cpu' ? bar.label : WORDS[bar.key]}</span></span>
        <!-- A new value cross-fades over the old one in one cell; it never counts (MET-008, MOT-008). -->
        <span class="slot">
          {#key bar.text}<span class="value" transition:crossFade
              >{bar.text}</span
            >{/key}
        </span>
        <span class="track" aria-hidden="true"><span class="fill" style:--fill={(bar.percent ?? 0) / 100}></span></span>
      </span>
    {/each}
  </span>
{/if}

<style>
  .none {
    color: var(--text-quiet);
    font-size: var(--text-sm);
  }

  .meters {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(100%, var(--space-16)), 1fr));
    gap: var(--space-2);
    inline-size: 100%;
  }

  /* A tile keeps its meters on one line: with a battery and a GPU's memory each meter may be narrower. */
  .meters:has(.battery) {
    grid-template-columns: repeat(auto-fit, minmax(min(100%, var(--space-12)), 1fr));
  }

  .meter {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
    min-inline-size: 0;
    color: var(--text-secondary);
    font-size: var(--text-sm);
  }

  .word {
    display: flex;
    align-items: center;
    gap: var(--space-1);
    overflow: hidden;
    color: var(--text-tertiary);
    font-size: var(--text-xs);
    white-space: nowrap;
  }

  .word :global(.icon) {
    flex: none;
    color: var(--text-quiet);
  }

  /* A narrow tile with five meters ends a long word with an ellipsis. */
  .name {
    overflow: hidden;
    text-overflow: ellipsis;
  }

  /* The battery's shape is its only mark of charging, so it has the colour of text, not the quiet one. */
  .battery .word :global(.icon) {
    color: var(--text-secondary);
  }

  .slot {
    display: grid;
  }

  .value {
    grid-area: 1 / 1;
    font-variant-numeric: tabular-nums;
    line-height: var(--leading-tight);
  }

  .meters.phone {
    container-type: inline-size;
    grid-template-columns: none;
    grid-auto-flow: column;
    grid-auto-columns: minmax(0, 1fr);
    gap: var(--space-1);
  }

  .phone .meter {
    display: grid;
    grid-template-columns: auto minmax(0, 1fr);
    align-items: center;
    gap: var(--border-focus);
  }

  .phone .name {
    position: absolute;
    inline-size: 1px;
    block-size: 1px;
    overflow: hidden;
    clip-path: inset(50%);
  }

  .phone .value {
    font-size: var(--text-xs);
    white-space: nowrap;
  }

  /* Stack the icon and value together when one line cannot fit the widest percentage. */
  @container (width < 11rem) {
    .phone .meter {
      grid-template-columns: minmax(0, 1fr);
      justify-items: center;
    }
  }

  @container (width < 14.5rem) {
    .phone:has(.meter:nth-child(4)) .meter {
      grid-template-columns: minmax(0, 1fr);
      justify-items: center;
    }
  }

  @container (width < 19rem) {
    .phone:has(.meter:nth-child(5)) .meter {
      grid-template-columns: minmax(0, 1fr);
      justify-items: center;
    }
  }

  .phone .track {
    inline-size: 100%;
    grid-column: 1 / -1;
  }

  .phone.container .memory {
    grid-column: span 2;
  }

  .track {
    display: block;
    block-size: var(--border-focus);
    background: var(--border-subtle);
    overflow: hidden;
  }

  /* Only transform moves (MOT-006). */
  .fill {
    display: block;
    block-size: 100%;
    background: var(--chart-series-2);
    transform: scaleX(var(--fill));
    transform-origin: left center;
    transition: transform var(--duration-base) var(--ease-enter);
  }

  /*
   * The list: one slot of one width for each metric, so each row has one height and the values of one metric make one
   * column. Each meter keeps its icon and word: the head of the column is not shown below 1100 px.
   */
  .compact {
    gap: var(--space-3);
  }

  .compact .meter {
    container-type: inline-size;
  }

  /* A slot narrower than its icon and word, below 1100 px, keeps the word: the word tells the values apart. */
  @container (max-width: 4.25rem) {
    .compact .word :global(.icon) {
      display: none;
    }
  }

  /* "310 of 512 MiB" stays on one line, so the row keeps its one height (MOT-007). */
  .container .memory .value,
  .compact .battery .value {
    white-space: nowrap;
  }

  .degraded {
    color: var(--status-warning-text);
  }

  .degraded .word :global(.icon) {
    color: var(--status-warning);
  }

  .degraded .fill {
    background: var(--status-warning);
  }

  /* The OS or the Settings choice (MOT-043): the bar is at its new length at once. */
  .reduced .fill {
    transition: none;
  }
</style>
