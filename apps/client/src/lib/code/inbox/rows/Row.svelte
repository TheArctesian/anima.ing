<script lang="ts">
  import { shownTitle } from '$lib/agent-threads/thread';
  import type { Anchor } from '$lib/overlay/helptip/placement';
  import CodeIcon from '../../icons/CodeIcon.svelte';
  import ProgramMark from '../../icons/ProgramMark.svelte';
  import StatusMark from '../../status/StatusMark.svelte';
  import { shortAge, STATUS_LOOKS } from '../../status/status';
  import type { RowAction } from '../actions';
  import type { InboxRow } from '../inbox';
  import './reflow.css';
  import RowPin from './RowPin.svelte';
  import BranchToggle from './BranchToggle.svelte';
  import RowActions from './RowActions.svelte';
  import RowTitle from './RowTitle.svelte';

  interface Props {
    item: InboxRow;
    /** A 78 px card (pinned, active, Working) or a 36 px one-liner (Snoozed, Settled). */
    kind: 'card' | 'slim';
    shelf: 'list' | 'snoozed' | 'settled';
    now: Date;
    /** The open thread. */
    open: boolean;
    /** In a multi-selection. */
    selected: boolean;
    renaming: boolean;
    /** Why settle, snooze and wake are off; `null` when the runner keeps them. */
    marksOff: string | null;
    onclick: (event: MouseEvent) => void;
    onMenu: (anchor: Anchor) => void;
    onAct: (action: RowAction) => void;
    onRename: (title: string | null) => void;
    /** The person saw the wake: Woke goes (T3's "Dismiss Woke notification"). */
    onDismiss: () => void;
    onToggleBranch?: () => void;
    /** Line two names the node first; the list grouped by node says it in the head of the section (TH183). */
    showNode?: boolean;
  }

  const { item, kind, shelf, now, open, selected, renaming, marksOff, onclick, onMenu, onAct, onRename, onDismiss, onToggleBranch, showNode = true }: Props = $props();
  let main: HTMLElement | undefined;
  let actionsWidth = $state(0);

  function dismiss(event: MouseEvent): void {
    // Transfer keyboard focus before the notification button leaves the row.
    if (event.detail === 0) main?.focus();
    onDismiss();
  }

  const { row, lineage } = $derived(item);
  const indent = $derived(lineage === undefined ? 0 : Math.min(lineage.depth, 3) + 1);
  const waiting = $derived(lineage?.waiting ?? 0);
  const title = $derived(shownTitle(row));
  const age = $derived(item.since === null ? '' : shortAge(item.since.getTime(), now.getTime()));
  /** The time left until a snoozed thread wakes, as T3 Code writes it: "now", "45m", "3h", "2d" (08 inbox 7). */
  const wakes = $derived(item.wakes === null ? '' : shortAge(now.getTime(), item.wakes.getTime()));
  /** A branch by its name; "HEAD", a checkout on no branch, says nothing and is not shown. */
  const branch = $derived(row.branch === null || row.branch === 'HEAD' ? null : row.branch);
  /** What the slot shows, in words: the slot itself is hidden while the row has focus, so the name keeps this copy (09 finding 5). */
  const said = $derived(kind === 'slim' && shelf === 'snoozed' ? (wakes === 'now' ? 'Wakes now' : `Wakes in ${wakes}`) : item.status !== null && (kind === 'card' || item.status === 'woke' || item.status === 'ready') ? STATUS_LOOKS[item.status].label : age);

  function oncontextmenu(event: MouseEvent): void {
    event.preventDefault();
    // The menu key gives no pointer: the menu opens under the row.
    const box = (event.currentTarget as HTMLElement).getBoundingClientRect();
    onMenu(event.clientX === 0 && event.clientY === 0 ? { left: box.left, top: box.top, width: box.width, height: box.height } : { left: event.clientX, top: event.clientY, width: 0, height: 0 });
  }

  /** A double-click with no modifier renames, as in T3 Code (08 inbox 5). */
  function ondblclick(event: MouseEvent): void {
    if (renaming || event.metaKey || event.ctrlKey || event.shiftKey || event.altKey) return;
    onAct('rename');
  }

  function onkeydown(event: KeyboardEvent): void {
    if (renaming) return;
    if (event.key === 'F2') onAct('rename');
    // The menu key and Shift+F10 open the row's menu under it, as right-click does (09 finding 6).
    else if (event.key === 'ContextMenu' || (event.key === 'F10' && event.shiftKey)) {
      const box = (event.currentTarget as HTMLElement).getBoundingClientRect();
      onMenu({ left: box.left, top: box.top, width: box.width, height: box.height });
    } else return;
    event.preventDefault();
  }
</script>

<!-- One thread of the inbox (02 sections 5.5 and 5.7). The row is one button; its hover actions sit beside it, not in it. -->
<li class="row {kind}" class:open class:selected class:recedes={item.recedes && !open && !selected} class:busy={item.status === 'working' || item.status === 'preparing'} class:woke={item.status === 'woke'} class:settled={shelf === 'settled'} data-thread={row.id} style:--lineage-indent={indent} style:--row-actions-width="{renaming ? 0 : actionsWidth}px" {oncontextmenu}>
  {#if lineage?.expanded !== undefined}
    <BranchToggle {title} expanded={lineage.expanded} onclick={onToggleBranch} />
  {/if}
  <svelte:element
    this={renaming ? 'div' : 'button'}
    bind:this={main}
    class="main"
    type={renaming ? undefined : 'button'}
    aria-current={open ? 'true' : undefined}
    aria-pressed={selected ? 'true' : undefined}
    {onclick}
    {ondblclick}
    {onkeydown}
    role={renaming ? 'group' : undefined}
    aria-label={renaming ? 'Rename thread' : undefined}
  >
    {#if lineage?.parentTitle !== undefined}<span class="hidden">Child of {lineage.parentTitle}.</span>{/if}
    {#if kind === 'card'}
      <!-- The program leads, in grey; the title and its status, then where the thread works (TH181, mockup code-bots). -->
      <span class="program">{@render mark()}</span>
      <span class="line one">
        <!-- The room of the pin: its button sits over it, beside the row's button, not in it (08 inbox 8). -->
        {#if row.pinned}<span class="pin-room" aria-hidden="true"></span><span class="hidden">Pinned.</span>{/if}
        <RowTitle {title} {renaming} {onRename} />
        {@render waitCount()}
        <span class="slot" aria-hidden="true">{#if item.status !== null}<StatusMark status={item.status} text={item.status === 'woke' || age === '' ? undefined : age} />{:else}<span class="age">{age}</span>{/if}</span>
        {#if said !== ''}<span class="hidden">{said}.</span>{/if}
      </span>
      <span class="line two">
        <span class="where">{#if showNode && item.node !== undefined}<span class="node">{item.node.name}</span>{#if item.project !== ''}<span class="sep" aria-hidden="true">·</span><span class="hidden">, </span>{/if}{/if}{item.project}{#if branch !== null}<span class="sep" aria-hidden="true">·</span><span class="hidden">, branch </span><span class="branch">{branch}</span>{/if}</span>
      </span>
    {:else}
      <span class="program">{@render mark()}</span>
      <RowTitle {title} {renaming} {onRename} />
      {@render waitCount()}
      <span class="hidden">{#if showNode && item.node !== undefined}{item.node.name}, {/if}{item.project}.</span>
      {#if said !== ''}<span class="hidden">{said}.</span>{/if}
      <span class="slot" aria-hidden="true">
        {#if shelf === 'snoozed'}<span class="wakes"><CodeIcon name="alarm-clock" />{wakes}</span>
        {:else if item.status === 'woke' || item.status === 'ready'}<StatusMark status={item.status} />
        {:else}<span class="age">{age}</span>{/if}
      </span>
    {/if}
  </svelte:element>
  {#if !renaming}
    {#if kind === 'card' && row.pinned}
      <RowPin onclick={() => onAct('unpin')} />
    {/if}
    <RowActions {kind} {shelf} marks={item.marked !== false} snoozes={item.state !== 'asks'} woke={item.status === 'woke'} {marksOff} {onAct} {onMenu} onDismiss={dismiss} bind:width={actionsWidth} />
  {/if}
</li>

{#snippet mark()}<ProgramMark program={row.program} />{/snippet}

{#snippet waitCount()}
  {#if waiting > 0}
    <span class="waiting"><span aria-hidden="true">{waiting} waiting</span><span class="hidden">{`${String(waiting)} ${waiting === 1 ? 'child needs you' : 'children need you'}`}.</span></span>
  {/if}
{/snippet}

<style>
  .waiting {
    flex: none;
    color: var(--text);
    font-variant-numeric: tabular-nums;
  }

  .row {
    position: relative;
    padding-block: var(--border-focus);
    padding-inline-start: calc(var(--lineage-indent) * var(--space-6));
    /* No content-visibility as in T3: its paint containment would clip the hover tips of the row. */
    list-style: none;
  }

  /* Only cards keep 2 px above and below; one-liners sit 36 px apart, as in T3 Code (08 inbox 15). */
  .row.slim {
    padding-block: 0;
  }

  .main {
    display: flex;
    inline-size: 100%;
    margin: 0;
    border: 0;
    border-radius: var(--radius-md);
    background: transparent;
    color: var(--text);
    font: inherit;
    text-align: start;
    cursor: pointer;
    user-select: none;
  }

  /* The mark spans both lines; the pin's room keeps its place after the mark (RowPin.svelte). */
  .card .main {
    display: grid;
    grid-template-columns: var(--icon-sm) minmax(0, 1fr);
    /* The 24px action targets extend below the 20px title line. */
    row-gap: calc(var(--space-1) / 2);
    column-gap: calc(var(--space-1) * 1.5);
    align-items: center;
    padding: var(--code-card-pad-block) var(--code-row-pad-inline);
  }

  .card .program {
    grid-row: 1 / 3;
    align-self: start;
    block-size: var(--space-5);
  }

  .slim .main {
    align-items: center;
    gap: var(--code-row-pad-inline);
    block-size: var(--code-slim);
    padding: 0 var(--code-row-pad-inline);
  }

  .row:hover .main {
    background: var(--surface-hover);
  }

  /* As T3 Code: the selected fill and the faint ring of the open row (08 inbox 27). */
  .selected .main {
    background: var(--surface-selected);
    box-shadow: inset 0 0 0 var(--border-thin) var(--border-subtle);
  }

  .open .main {
    background: var(--surface-selected);
  }

  .main:focus-visible {
    outline: none;
    box-shadow: inset 0 0 0 var(--border-focus) var(--focus-ring);
  }

  .line {
    display: flex;
    align-items: center;
    gap: calc(var(--space-1) * 1.5);
    min-inline-size: 0;
  }

  .one {
    block-size: var(--space-5);
    font-size: var(--code-text-body);
  }

  .two {
    color: var(--code-quiet-text);
    font-size: var(--code-text-meta);
  }

  .wakes :global(.code-icon) {
    inline-size: var(--text-xs);
    block-size: var(--text-xs);
  }

  .pin-room {
    flex: none;
    inline-size: var(--text-xs);
  }

  .where {
    flex: 1;
    min-inline-size: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  /* The mark of the program is grey and faded unless the row is open, hovered or focused (TH181). */
  .program {
    display: inline-flex;
    flex: none;
    align-items: center;
    color: var(--code-quiet-text);
    opacity: var(--code-faded);
    filter: grayscale(1);
  }

  /* The status or the age fades as the hover actions take its place, as T3's time label does. */
  .slot {
    transition: opacity var(--spring-snappy);
    display: inline-flex;
    flex: none;
    align-items: center;
    justify-content: flex-end;
    min-inline-size: var(--space-8);
    margin-inline-start: auto;
    font-size: var(--code-text-meta);
    font-variant-numeric: tabular-nums;
  }

  /* Reserve the same padding as the persistent Woke button, even before hover. */
  .woke .slot { padding-inline: calc(var(--space-1) * 1.5); }

  /* The hover actions sit over the end of the first line: its slot makes room for them only while they show. */
  .row:hover .slot,
  .row:has(:global(:focus-visible)) .slot {
    min-inline-size: max(var(--space-8), var(--row-actions-width));
  }

  .age {
    color: var(--code-quiet-text);
  }

  .sep {
    margin-inline: var(--space-1);
  }

  .wakes {
    display: inline-flex;
    gap: var(--space-1);
    align-items: center;
    color: var(--accent);
  }

  /* The hover actions take the place of the status or the age (02 section 5.5). Hidden from sight only: the words stay
     in the row's name, so a focused row still says "Approval" or "Failed" (09 finding 5). */
  .row:hover .slot,
  .row:has(:global(:focus-visible)) .slot,
  .woke .slot {
    opacity: 0;
  }

  /* A Working or Setting up row at 0.7, back to 1 on hover or focus (08 inbox 19). */
  .busy .main {
    opacity: var(--code-working-dim);
  }

  /* The tile of a colour mark (UI-014) gives contrast to the colour only: a grey mark has none. */
  .program :global(.tile) {
    opacity: 0;
  }

  /* In Settled the mark stays grey even when the row is open (08 inbox 20). */
  .open:not(.settled) .program,
  .row:hover .program,
  .row:has(:global(:focus-visible)) .program {
    opacity: 1;
    filter: none;
  }

  .open:not(.settled) .program :global(.tile),
  .row:hover .program :global(.tile),
  .row:has(:global(:focus-visible)) .program :global(.tile) {
    opacity: var(--tile-shown);
  }

  .row:hover .main,
  .row:has(:global(:focus-visible)) .main {
    opacity: 1;
  }

  .recedes .main,
  .settled .main {
    color: var(--code-quiet-text);
  }

  .recedes :global(.title) {
    font-weight: var(--weight-regular);
  }

  .row:hover .main,
  .row:has(:global(:focus-visible)) .main {
    color: var(--text);
  }

  .hidden {
    position: absolute;
    inline-size: 1px;
    block-size: 1px;
    overflow: hidden;
    clip-path: inset(50%);
    white-space: nowrap;
  }

  @media (any-pointer: coarse), (width < 40rem) {
    .slim .main { min-block-size: var(--target-min-touch); }
  }
</style>
