<script lang="ts">
  import type { AgentAccount } from '$lib/agent-usage/api';
  import { usageDialog } from '$lib/agent-usage/modal/dialog.svelte';
  import { sourceName } from '$lib/agent-usage/report/words';
  import { limitFill, limitLevel, limitText, windowWords } from '$lib/agent-usage/view/accounts';
  import { lastUseText } from '$lib/agent-usage/view/sessions';
  import { press } from '$lib/motion/roles/press';
  import { popover } from '$lib/motion/roles/transitions';
  import CodeIcon from '../icons/CodeIcon.svelte';
  import { menuPlace } from '../kit/menu';
  import Tooltip from '../kit/Tooltip.svelte';
  import type { LimitsRead } from './api';
  import { nearestLimit, nearestWords } from './limits';

  interface Props {
    read: LimitsRead;
    /** The element whose start edge the panel lines up with, such as the column of the inbox; the button when absent. */
    along?: () => HTMLElement | undefined;
  }

  const { read, along }: Props = $props();
  const id = $props.id();
  let accounts = $state<readonly AgentAccount[]>([]);
  let open = $state(false);
  let now = $state(Date.now());
  let trigger = $state<HTMLButtonElement>();
  let panel = $state<HTMLElement>();
  const nearest = $derived(nearestLimit(accounts));
  const level = $derived(nearest === null ? 'normal' : limitLevel(nearest.limit));

  /** The accounts again; a failed read keeps the last ones, and the button hides while none is known. */
  async function load(): Promise<void> {
    const result = await read();
    now = Date.now();
    if (result.ok) accounts = result.value;
  }

  $effect(() => {
    void load();
  });

  /** The panel leaves, so the focus goes to its button first: the dialog gives it back there when it closes (AU-14). */
  function openUsage(): void {
    open = false;
    trigger?.focus();
    usageDialog.show();
  }

  function toggle(): void {
    open = !open;
    if (open) void load();
  }

  function close(back: boolean): void {
    open = false;
    if (back) trigger?.focus();
  }

  function onOutside(event: PointerEvent): void {
    if (!open || !(event.target instanceof Node) || panel?.contains(event.target) === true || trigger?.contains(event.target) === true) return;
    close(false);
  }

  function onkeydown(event: KeyboardEvent): void {
    if (event.key !== 'Escape') return;
    event.preventDefault();
    close(true);
  }

  function place(node: HTMLElement): void {
    if (trigger === undefined) return;
    const button = trigger.getBoundingClientRect();
    const edge = along?.()?.getBoundingClientRect() ?? button;
    const spot = menuPlace(
      { left: edge.left, top: button.top, width: edge.width, height: button.height },
      { width: node.offsetWidth, height: node.offsetHeight },
      { width: document.documentElement.clientWidth, height: document.documentElement.clientHeight },
      { side: 'above', align: 'start', gap: Number.parseFloat(getComputedStyle(node).marginBlockEnd) || 0 },
    );
    node.style.insetInlineStart = `${String(spot.left)}px`;
    node.style.insetBlockStart = `${String(spot.top)}px`;
  }
</script>

<svelte:document onpointerdown={onOutside} />

<!-- The nearest limit of the tool row (TH180): it opens the limits of each account, and opens the Agent usage dialog (AU-14). -->
{#if nearest !== null}
  <Tooltip text="Limits">
    <button
      type="button"
      class="trigger {level}"
      aria-label="Limits: {sourceName(nearest.account.source)} {windowWords(nearest.limit.window)}, {nearestWords(nearest.limit)}"
      aria-expanded={open}
      aria-controls="{id}-panel"
      bind:this={trigger}
      onclick={toggle}
      {@attach press()}
    >
      <CodeIcon name="chart-no-axes-column" /><span class:percent={!nearest.limit.reached}>{nearestWords(nearest.limit)}</span>
    </button>
  </Tooltip>
{/if}
{#if open}
  <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
  <section id="{id}-panel" class="panel" aria-label="Limits" bind:this={panel} {onkeydown} transition:popover={{ from: trigger }} {@attach place}>
    <header><h2>Limits</h2><span class="quiet">one for each account, shared by its devices</span></header>
    <ul>
      {#each accounts as account (account.key)}
        <li aria-label="{sourceName(account.source)} account {account.shortKey}">
          <div class="head">
            <b>{sourceName(account.source)}</b>{#if account.plan !== null}<span class="quiet">{account.plan}</span>{/if}
          </div>
          <span class="small quiet">account <span class="mono">{account.shortKey}</span> · reported {lastUseText(account.reportedAt, now).toLowerCase()}</span>
          {#each account.limits as limit (limit.window)}
            <div class="limit">
              <div class="line"><span>{windowWords(limit.window)}</span><span class="quiet">{limitText(limit, now)}</span></div>
              <span class="track" role="meter" aria-label="{windowWords(limit.window)} used" aria-valuemin="0" aria-valuemax="100" aria-valuenow={limitFill(limit)}>
                <i class={limitLevel(limit)} style:inline-size="{limitFill(limit)}%"></i>
              </span>
            </div>
          {/each}
        </li>
      {/each}
    </ul>
    <button type="button" class="more" onclick={openUsage}>Agent usage<CodeIcon name="arrow-right" /></button>
  </section>
{/if}

<style>
  .trigger {
    display: inline-flex;
    gap: var(--space-1);
    align-items: center;
    block-size: var(--code-control-dense);
    padding: 0 var(--space-2);
    border: 0;
    border-radius: var(--radius-md);
    background: none;
    color: var(--code-quiet-text);
    font: inherit;
    font-size: var(--code-text-meta);
    font-variant-numeric: tabular-nums;
    cursor: pointer;
  }

  .percent { white-space: nowrap; }

  @container thread-inbox (inline-size < 14em) {
    .trigger { padding-inline: min(var(--space-1), 4px); }
  }

  @container thread-inbox (inline-size < 7rem) {
    /* The percentage is the label. Give it the full space beside the resize rail. */
    .trigger:has(.percent) :global(.code-icon) { display: none; }
  }

  .trigger.high {
    color: var(--status-warning-text);
  }

  .trigger.reached {
    color: var(--status-down-text);
  }

  .trigger:hover,
  .trigger[aria-expanded='true'] {
    background: var(--surface-hover);
  }

  .trigger:focus-visible,
  .more:focus-visible {
    outline: var(--border-focus) solid var(--focus-ring);
    outline-offset: calc(var(--border-focus) * -1);
  }

  .panel {
    box-sizing: border-box;
    position: fixed;
    z-index: var(--layer-popover);
    display: flex;
    flex-direction: column;
    inline-size: min(calc(var(--space-16) * 5), calc(100vw - var(--space-8)));
    margin-block-end: var(--code-offset);
    margin-inline-start: var(--space-2);
    padding: var(--space-3) var(--space-4) var(--space-2);
    border-radius: var(--radius-md);
    background: var(--surface-overlay);
    box-shadow: var(--elevation-2);
    font-size: var(--code-text-body);
  }

  header {
    display: flex;
    flex-direction: column;
    padding-block-end: var(--space-1);
  }

  h2 {
    margin: 0;
    font-size: var(--code-text-body);
    font-weight: var(--weight-medium);
  }

  .quiet {
    color: var(--text-secondary);
  }

  header .quiet,
  .small {
    font-size: var(--code-text-meta);
  }

  ul {
    margin: 0;
    padding: 0;
    list-style: none;
  }

  li {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    padding: var(--space-3) 0;
    border-block-end: var(--border-thin) solid var(--border-subtle);
  }

  .head {
    display: flex;
    gap: var(--space-2);
    align-items: baseline;
  }

  b {
    font-weight: var(--weight-medium);
  }

  .small {
    margin-block-start: calc(var(--space-1) * -1);
  }

  .mono {
    font-family: var(--font-mono);
  }

  .limit {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
  }

  .line {
    display: flex;
    justify-content: space-between;
    gap: var(--space-3);
  }

  .track {
    display: block;
    block-size: calc(var(--space-1) * 1.5);
    border-radius: var(--radius-sm);
    background: var(--surface-selected);
  }

  .track i {
    display: block;
    block-size: 100%;
    border-radius: var(--radius-sm);
  }

  .track i.normal {
    background: var(--chart-series-1);
  }

  .track i.high {
    background: var(--status-warning);
  }

  .track i.reached {
    background: var(--status-down);
  }

  .more {
    display: flex;
    inline-size: 100%;
    border: 0;
    background: none;
    font: inherit;
    cursor: pointer;
    align-items: center;
    justify-content: space-between;
    padding-block-start: var(--space-2);
    border-radius: var(--radius-sm);
    color: var(--accent);
  }
</style>
