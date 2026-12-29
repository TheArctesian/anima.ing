<script lang="ts" module>
  import type { SessionRow } from '../api';
  import type { ShareRow as UsageRow } from '../sorting/columns';
  export type ShareRow = UsageRow;
</script>

<script lang="ts">
  import { tick } from 'svelte';
  import Odometer from '$lib/motion/odometer/Odometer.svelte';
  import OsIcon from '$lib/devices/os/OsIcon.svelte';
  import Icon from '$lib/icons/Icon.svelte';
  import BatteryMark from '$lib/metrics/battery/BatteryMark.svelte';
  import { shareColumns, shareValue, type ShareColumn } from '../sorting/columns';
  import SortButton from '../sorting/SortButton.svelte';
  import { ariaSort, nextOrder, orderWords, sortRows, type SortOrder } from '../sorting/sorting';
  import type { Count } from '../query';
  import { tokens, whole } from '../report/units';
  import { costText } from '../report/words';
  import RowSessions from './tips/RowSessions.svelte';
  import { RowTip } from './tips/row-tip.svelte';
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
    /** The sessions of a line, for the tip that its count opens (AU-14); a table without it has no tip. */
    sessionsOf?: (key: string) => readonly SessionRow[];
    /** How many sessions the hub did not send. */
    sessionsLeftOut?: number;
    /** The host that every repository of the page has, left out of a name. */
    host?: string;
    /** The time of now, in milliseconds. */
    now?: number;
  }

  const { label, note, head, rows, count, picked = null, onPick, sessionsOf, sessionsLeftOut = 0, host = '', now = 0 }: Props = $props();
  const tip = new RowTip();
  let table = $state<HTMLTableElement>();

  export function revealFirst(pointer?: { x: number; y: number }): void {
    const first = table?.tBodies[0]?.rows[0] ?? table;
    if (!first?.scrollIntoView) return;
    // Scrolling a row under the click that selected this split is not a hover.
    tip.stationary = pointer;
    first.scrollIntoView({ block: 'nearest', inline: 'nearest' });
  }
  async function revealSortedRow(): Promise<void> {
    const header = document.activeElement;
    if (!(header instanceof HTMLElement) || !table?.tHead?.contains(header)) return;
    await tick();
    if (document.activeElement !== header) return;
    revealFirst();
    // At large text sizes the header and result may not both fit. Keep the active control visible.
    header.scrollIntoView?.({ block: 'nearest', inline: 'nearest' });
  }

  const shown = $derived(tip.shown);
  const shownRow = $derived(shown === null ? undefined : rows.find((row) => row.key === shown.key));
  const sum = $derived(rows.reduce((all, row) => all + (row.sums === null ? 0 : countOf(row.sums, count)), 0));
  /** A row with a mark and a model is one line: the mark, then the model; the name is for a screen reader. */
  const inline = (row: ShareRow) => row.icon !== undefined && row.detail !== undefined;
  const columns = $derived(shareColumns(head));
  /** The column that the operator sorts by; null keeps the order that the page gives (AU-13). */
  let order = $state<SortOrder<ShareColumn> | null>(null);
  const sorted = $derived([...rows.filter((row) => row.pinned === true), ...sortRows(rows.filter((row) => row.pinned !== true), order, shareValue)]);
  const sortedWords = $derived(orderWords(columns, order));
</script>

<!-- The counts of each line, with the share of what the page counts as a bar and as the last number. -->
<div class="block">
  <div class="over"><span class="label">{label}</span><span class="note">{note}</span></div>
  <table bind:this={table} {@attach tip.listen}>
    <caption class="sr">{sortedWords === null ? label : `${label}, ${sortedWords}`}</caption>
    <thead>
      <tr>
        {#each columns as column (column.column)}
          <th scope="col" class:n={column.numeric} aria-sort={ariaSort(order, column.column)}>
            <SortButton {column} {order} onSort={(chosen) => { order = nextOrder(order, chosen); void revealSortedRow(); }} />
          </th>
        {/each}
      </tr>
    </thead>
    <tbody>
      {#each sorted as row (row.key)}
        {@const sums = row.sums}
        <tr
          aria-selected={onPick === undefined ? undefined : picked === row.key}
          onpointerenter={(event) => { if (sessionsOf) tip.point({ key: row.key, anchor: event.currentTarget }, event); }}
          onpointermove={(event) => { if (sessionsOf) tip.point({ key: row.key, anchor: event.currentTarget }, event); }}
          onpointerleave={() => { tip.unhovered(row.key); }}
          onfocusin={(event) => {
            if (sessionsOf !== undefined && event.target instanceof Element && event.target.matches(':focus-visible')) tip.focused({ key: row.key, anchor: event.currentTarget });
          }}
          onfocusout={(event) => {
            if (!(event.relatedTarget instanceof Node && event.currentTarget.contains(event.relatedTarget))) tip.unfocused(row.key);
          }}
        >
          <th scope="row" colspan={sums === null ? 5 : undefined}>
            <span class="line">
              {#if row.icon !== undefined}<span class="mark" title={row.name}><Icon name={row.icon} size="sm" /></span>{/if}
              {#if row.system !== undefined}<OsIcon os={row.system.os} distribution={row.system.distribution} size="sm" />{/if}
              {#if onPick === undefined || row.fixed === true}
                <span class="name" title={row.full}>{row.name}</span>
              {:else}
                <button type="button" aria-pressed={picked === row.key} onclick={() => { onPick(picked === row.key ? null : row.key); }}>
                  {#if inline(row)}<span class="sr">{`${row.name} `}</span><span class="detail inline">{row.detail}</span>{:else}<span class="name" title={row.full}>{row.name}</span>{/if}
                </button>
              {/if}
              {#if row.battery != null}<BatteryMark battery={row.battery} />{/if}
            </span>
            {#if row.detail !== undefined && !inline(row)}<span class="detail">{row.detail}</span>{/if}
            {#if row.state !== undefined}<span class="state" class:reads={row.state.reads}>{row.state.words}</span>{/if}
          </th>
          {#if sums !== null}
            <td class="n">
              {#if sessionsOf === undefined}
                <Odometer value={whole(sums.sessions)} />
              {:else}
                <button
                  type="button"
                  class="count"
                  aria-haspopup="true"
                  aria-expanded={shown?.key === row.key}
                  aria-label="{whole(sums.sessions)} sessions: show the sessions of {row.name}"
                  onclick={(event) => { tip.toggle({ key: row.key, anchor: event.currentTarget.closest('tr') ?? event.currentTarget }); }}
                ><Odometer value={whole(sums.sessions)} /></button>
              {/if}
            </td>
            <td class="n"><Odometer value={whole(sums.prompts)} /></td>
            <td class="n"><Odometer value={tokens(totalTokens(sums))} /></td>
            <td class="n">
              <span class="cost">
                <span class="track" aria-hidden="true"><i style:inline-size="{share(countOf(sums, count), sum) * 100}%"></i></span>
                <span><Odometer value={costText(sums)} /></span>
              </span>
            </td>
          {/if}
        </tr>
      {/each}
    </tbody>
  </table>
</div>
{#if shown !== null && shownRow !== undefined && sessionsOf !== undefined}
  <RowSessions
    name={shownRow.detail !== undefined && shownRow.icon === undefined ? shownRow.name : `${shownRow.name} ${shownRow.detail ?? ''}`.trim()}
    sessions={sessionsOf(shown.key)}
    leftOut={sessionsLeftOut}
    {host}
    {now}
    anchor={shown.anchor}
    onenter={() => { if (tip.shown) tip.hovered(tip.shown); }}
    onleave={() => { if (tip.shown) tip.unhovered(tip.shown.key); }}
  />
{/if}
<svelte:document
  onpointerdown={(event) => {
    if (tip.shown === null) return;
    if (event.target instanceof Element && event.target.closest('[data-row-sessions], .block') !== null) return;
    tip.dismiss();
  }}
/>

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
    scroll-margin-block-end: var(--space-6);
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

  /* The count is a button that opens the sessions of its line: it reads as a number, and shows a line on hover. */
  .count {
    font-variant-numeric: tabular-nums;
    text-decoration: underline dotted;
    text-underline-offset: var(--space-1);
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

    tbody th:has(.state) {
      min-inline-size: 0;
      padding-inline-start: var(--space-1);
    }

    .track {
      display: none;
    }
  }
</style>
