<script lang="ts" module>
  import type { IconName } from '$lib/icons/icons';
  import type { DeviceSystem, UsageSums } from '../api';
  import type { BatteryBar } from '$lib/metrics/battery/battery';

  /** One line of a table of shares: a program and model, or a device. */
  export interface ShareRow {
    readonly key: string;
    readonly name: string;
    /** A second, quieter part of the name: the model. */
    readonly detail?: string;
    /** The state of a device's daemon, in words; `reads` is the working state. */
    readonly state?: { readonly words: string; readonly reads: boolean };
    /** The battery of a device that has one (MET-032). */
    readonly battery?: BatteryBar | null;
    /** The counts; null for a device that sends none. */
    readonly sums: UsageSums | null;
    /** The mark of a program: it stands for the name, and the model is the one line beside it (AU-12). */
    readonly icon?: IconName;
    /** The system of a device, for its logo (UI-015). */
    readonly system?: DeviceSystem;
  }
</script>

<script lang="ts">
  import OsIcon from '$lib/devices/os/OsIcon.svelte';
  import Icon from '$lib/icons/Icon.svelte';
  import BatteryMark from '$lib/metrics/battery/BatteryMark.svelte';
  import { shareColumns, shareValue, type ShareColumn } from '../sorting/columns';
  import SortButton from '../sorting/SortButton.svelte';
  import { ariaSort, nextOrder, orderWords, sortRows, type SortOrder } from '../sorting/sorting';
  import type { Count } from '../query';
  import { tokens, whole } from '../report/units';
  import { costText } from '../report/words';
  import { countOf, share, totalTokens } from './shape';

  interface Props {
    /** The label over the table, and its accessible name. */
    label: string;
    /** A quiet line beside the label. */
    note: string;
    /** The header of the first column. */
    head: string;
    rows: readonly ShareRow[];
    /** What the share bars count. */
    count: Count;
    /** The key of the picked row; null for none. Only a table with `onPick` has one. */
    picked?: string | null;
    onPick?: (key: string | null) => void;
  }

  const { label, note, head, rows, count, picked = null, onPick }: Props = $props();
  const sum = $derived(rows.reduce((all, row) => all + (row.sums === null ? 0 : countOf(row.sums, count)), 0));
  /** A row with a mark and a model is one line: the mark, then the model; the name is for a screen reader. */
  const inline = (row: ShareRow) => row.icon !== undefined && row.detail !== undefined;
  const columns = $derived(shareColumns(head));
  /** The column that the operator sorts by; null keeps the order that the page gives (AU-13). */
  let order = $state<SortOrder<ShareColumn> | null>(null);
  const sorted = $derived(sortRows(rows, order, shareValue));
  const sortedWords = $derived(orderWords(columns, order));
</script>

<!-- The counts of each line, with the share of what the page counts as a bar and as the last number. -->
<div class="block">
  <div class="over"><span class="label">{label}</span><span class="note">{note}</span></div>
  <table>
    <caption class="sr">{sortedWords === null ? label : `${label}, ${sortedWords}`}</caption>
    <thead>
      <tr>
        {#each columns as column (column.column)}
          <th scope="col" class:n={column.numeric} aria-sort={ariaSort(order, column.column)}>
            <SortButton {column} {order} onSort={(chosen) => { order = nextOrder(order, chosen); }} />
          </th>
        {/each}
      </tr>
    </thead>
    <tbody>
      {#each sorted as row (row.key)}
        {@const sums = row.sums}
        <tr aria-selected={onPick === undefined ? undefined : picked === row.key}>
          <th scope="row" colspan={sums === null ? 5 : undefined}>
            <span class="line">
              {#if row.icon !== undefined}<span class="mark" title={row.name}><Icon name={row.icon} size="sm" /></span>{/if}
              {#if row.system !== undefined}<OsIcon os={row.system.os} distribution={row.system.distribution} size="sm" />{/if}
              {#if onPick === undefined}
                <span class="name">{row.name}</span>
              {:else}
                <button type="button" aria-pressed={picked === row.key} onclick={() => { onPick(picked === row.key ? null : row.key); }}>
                  {#if inline(row)}<span class="sr">{`${row.name} `}</span><span class="detail inline">{row.detail}</span>{:else}<span class="name">{row.name}</span>{/if}
                </button>
              {/if}
              {#if row.battery != null}<BatteryMark battery={row.battery} />{/if}
            </span>
            {#if row.detail !== undefined && !inline(row)}<span class="detail">{row.detail}</span>{/if}
            {#if row.state !== undefined}<span class="state" class:reads={row.state.reads}>{row.state.words}</span>{/if}
          </th>
          {#if sums !== null}
            <td class="n">{whole(sums.sessions)}</td>
            <td class="n">{whole(sums.prompts)}</td>
            <td class="n">{tokens(totalTokens(sums))}</td>
            <td class="n">
              <span class="cost">
                <span class="track" aria-hidden="true"><i style:inline-size="{share(countOf(sums, count), sum) * 100}%"></i></span>
                <span>{costText(sums)}</span>
              </span>
            </td>
          {/if}
        </tr>
      {/each}
    </tbody>
  </table>
</div>

<style>
  .block {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    min-inline-size: 0;
    /* In a narrow window the table scrolls inside its block, and the page does not. */
    overflow-x: auto;
    container-type: inline-size;
  }

  .over {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    justify-content: space-between;
    gap: var(--space-1) var(--space-3);
  }

  .label,
  thead th {
    color: var(--text-secondary);
    font-size: var(--text-sm);
    font-weight: var(--weight-medium);
    letter-spacing: var(--tracking-small);
  }

  .note {
    color: var(--text-secondary);
    font-size: var(--text-xs);
  }

  table {
    inline-size: 100%;
    border-collapse: collapse;
    /* No fill: the rows' lines group the table (operator, 2026-12-04). */
    border-block-end: var(--border-thin) solid var(--border-subtle);
    font-size: var(--text-sm);
  }

  th,
  td {
    padding: var(--space-3) var(--space-4);
    text-align: start;
  }

  tbody tr {
    border-block-start: var(--border-thin) solid var(--border-subtle);
  }

  tbody tr[aria-selected='true'] {
    background: var(--surface-selected);
  }

  tbody th {
    font-weight: var(--weight-regular);
  }

  /* A number column is as wide as its numbers; the name takes the rest. */
  .n {
    inline-size: 1%;
  }

  .n {
    font-variant-numeric: tabular-nums;
    text-align: end;
    white-space: nowrap;
  }

  td.n:not(:last-child) {
    color: var(--text-secondary);
  }

  .name {
    font-weight: var(--weight-medium);
  }

  /* The name of a line keeps its words whole: the model or the state is its own line under it, and in a narrow window
     the table scrolls inside its block instead of breaking a name into pieces. */
  tbody th {
    min-inline-size: calc(var(--space-16) * 2.5);
    white-space: nowrap;
  }

  /* The mark, the name and the battery stand on one line. */
  .line {
    display: inline-flex;
    align-items: center;
    gap: var(--space-2);
  }

  .mark {
    display: inline-flex;
  }

  .detail,
  .state {
    display: block;
    color: var(--text-secondary);
  }

  /* A model beside the mark of its program is the name of its line. */
  .detail.inline {
    display: inline;
    color: inherit;
    font-weight: var(--weight-medium);
  }

  /* A state is a sentence: it may wrap. */
  .state {
    white-space: normal;
  }

  .state.reads {
    color: var(--status-up-text);
  }

  button {
    padding: 0;
    border: 0;
    background: transparent;
    color: inherit;
    font: inherit;
    cursor: pointer;
  }

  button:focus-visible {
    outline: var(--border-focus) solid var(--accent);
    outline-offset: var(--border-focus);
  }

  .cost {
    display: flex;
    align-items: center;
    justify-content: flex-end;
    gap: var(--space-2);
  }

  .track {
    inline-size: var(--space-16);
    block-size: var(--space-1);
    border-radius: var(--radius-sm);
    background: var(--surface-selected);
  }

  .track i {
    display: block;
    block-size: 100%;
    border-radius: var(--radius-sm);
    background: var(--chart-series-1);
  }

  .sr {
    position: absolute;
    overflow: hidden;
    inline-size: 1px;
    block-size: 1px;
    clip-path: inset(50%);
    white-space: nowrap;
  }

  /* A narrow block keeps the cost in sight: closer cells and no share bar, whose number is the cost beside it. */
  @container (max-width: 42rem) {
    th,
    td {
      padding-inline: var(--space-2);
    }

    .track {
      display: none;
    }
  }
</style>
