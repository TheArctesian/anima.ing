<script lang="ts">
  import { resolve } from '$app/paths';
  import Icon from '$lib/icons/Icon.svelte';
  import { press } from '$lib/motion/roles/press';
  import { popover } from '$lib/motion/roles/transitions';
  import { coverWhile } from '$lib/overlay/overlay.svelte';
  import { placeBesideBar } from '$lib/sessions/live/live';
  import { dayText, monthlyRows, usedText, type MonthlyFigures } from '../monthly';
  import type { UsageAnswer } from '../usage';
  import { segments, shareText } from './categories';
  import { HoverPanel } from './hover.svelte';

  interface Props {
    read: () => Promise<UsageAnswer>;
    /** In the iPhone and iPad app no words tell the person to pay outside the App Store (M5-10). */
    store?: boolean;
    onnavigate?: () => void;
  }

  const { read, store = false, onnavigate }: Props = $props();
  const REFRESH_MS = 10 * 60_000;
  const RADIUS = 6;
  const AROUND = 2 * Math.PI * RADIUS;

  const id = $props.id();
  const shown = new HoverPanel();
  let usage = $state.raw<MonthlyFigures | null>(null);
  let button = $state<HTMLButtonElement>();
  let panel = $state<HTMLElement>();
  let link = $state<HTMLAnchorElement>();

  const open = $derived(shown.open && usage !== null);
  const level = $derived(usage === null || usage.warning === null ? 'normal' : usage.warning === 80 ? 'high' : 'reached');
  const rows = $derived(usage === null ? [] : monthlyRows(usage, store));

  coverWhile(() => open);

  /** A failed read keeps the last figures. A plan with no monthly usage, or a pool with it switched off, has no meter. */
  async function load(): Promise<void> {
    const answer = await read();
    if (answer.state !== 'figures') return;
    const monthly = answer.usage.monthly;
    if (monthly?.state === 'unavailable') return;
    usage = monthly === null || monthly.state === 'no_budget' ? null : monthly;
  }

  $effect(() => {
    void load();
    const timer = setInterval(() => void load(), REFRESH_MS);
    return () => {
      clearInterval(timer);
      shown.close();
    };
  });

  $effect(() => {
    if (open) void load();
  });

  /** A press moves the focus in, so the keyboard reaches the link; a pointer that only rests there moves nothing. */
  $effect(() => {
    if (shown.pinned) link?.focus();
  });

  function close(): void {
    const held = panel?.contains(document.activeElement) === true;
    shown.close();
    if (held) button?.focus();
  }

  function onkeydown(event: KeyboardEvent): void {
    if (!open) return;
    const leaves = event.key === 'Tab' && panel?.contains(document.activeElement) === true;
    if (event.key !== 'Escape' && !leaves) return;
    event.preventDefault();
    close();
  }

  function onpointerdown(event: PointerEvent): void {
    const inside = event.target instanceof Node && (button?.contains(event.target) === true || panel?.contains(event.target) === true);
    if (open && !inside) shown.close();
  }

  function follow(): void {
    shown.close();
    onnavigate?.();
  }
</script>

<svelte:document {onkeydown} {onpointerdown} />

{#if usage !== null}
  <!-- tabindex="0": WebKit skips plain buttons when Tab is pressed unless they are focusable (NAV-005). -->
  <button
    type="button"
    class="usage-meter {level}"
    tabindex="0"
    bind:this={button}
    aria-label="Monthly usage: {usedText(usage)}"
    aria-expanded={open}
    aria-controls="{id}-panel"
    onclick={() => { shown.press(); }}
    onpointerenter={(event) => { shown.enter(event); }}
    onpointerleave={(event) => { shown.leave(event); }}
    {@attach press()}
  >
    <svg viewBox="0 0 16 16" aria-hidden="true">
      <circle class="ring" cx="8" cy="8" r={RADIUS} />
      <circle class="fill" cx="8" cy="8" r={RADIUS} stroke-dasharray="{(Math.min(100, usage.usedPercent) / 100) * AROUND} {AROUND}" />
    </svg>
  </button>
{/if}

{#if open && usage !== null}
  <div
    class="panel"
    id="{id}-panel"
    role="group"
    aria-label="Monthly usage"
    bind:this={panel}
    onpointerenter={(event) => { shown.enter(event); }}
    onpointerleave={(event) => { shown.leave(event); }}
    transition:popover={{ from: button }}
    {@attach (node) => placeBesideBar(node, () => button)}
  >
    <p class="line heading"><span>Monthly usage</span><span class="value">{usedText(usage)}</span></p>
    <div class="track" aria-hidden="true">
      {#each segments(usage.categories) as segment (segment.kind)}<i class={segment.kind} style:inline-size="{segment.width}%"></i>{/each}
    </div>
    {#if usage.categories.length === 0}
      <p class="quiet">Nothing has used it yet this month.</p>
    {:else}
      <ul>
        {#each usage.categories as category (category.kind)}
          <li class="line"><span class="name"><i class={category.kind} aria-hidden="true"></i>{category.label}</span><span class="value">{shareText(category.percent)}</span></li>
        {/each}
      </ul>
    {/if}
    {#if level === 'normal'}
      <p class="quiet">Starts again on {dayText(usage.startsAgain)}.</p>
    {:else}
      <p class="notice {level}">{rows[0]?.hint}</p>
    {/if}
    {#if usage.extra.on}<p class="line quiet"><span>Extra use</span><span>{rows[1]?.value}</span></p>{/if}
    <a href="{resolve('/settings')}#settings-billing" tabindex="0" bind:this={link} onclick={follow}>Plan and billing<Icon name="carbon:arrow-right" size="sm" /></a>
  </div>
{/if}

<style>
  /* On the row of the hub, over its trailing end: the row keeps its height and the name makes room (MOT-007). */
  .usage-meter {
    position: absolute;
    inset-block-start: calc(-1 * var(--border-focus));
    inset-inline-end: var(--space-1);
    display: grid;
    place-items: center;
    box-sizing: border-box;
    inline-size: var(--control-md);
    block-size: var(--control-md);
    padding: 0;
    border: 0;
    border-radius: var(--radius-control);
    background: transparent;
  }

  .usage-meter:hover,
  .usage-meter[aria-expanded='true'] {
    background: var(--surface-hover);
  }

  .usage-meter:focus-visible,
  a:focus-visible {
    outline: var(--border-focus) solid var(--accent);
    outline-offset: calc(-1 * var(--border-focus));
  }

  a:focus-visible {
    outline-offset: var(--border-focus);
  }

  svg {
    inline-size: var(--icon-md);
    block-size: var(--icon-md);
    transform: rotate(-90deg);
  }

  circle {
    fill: none;
    stroke-width: 2.5;
  }

  .ring {
    stroke: var(--border-strong);
  }

  .fill {
    stroke: var(--accent);
  }

  .high .fill {
    stroke: var(--status-warning);
  }

  .reached .fill {
    stroke: var(--status-down);
  }

  /* In the rail it is a cell of its own, above the dot of the hub, so both stay on the centre line of the icons. */
  :global(:root[data-nav='icons']) .usage-meter {
    position: static;
    order: -1;
    inline-size: 100%;
    border-radius: 0;
    background: var(--surface-raised);
  }

  :global(:root[data-nav='icons']) .usage-meter:hover,
  :global(:root[data-nav='icons']) .usage-meter[aria-expanded='true'] {
    background: var(--surface-hover);
  }

  .panel {
    position: fixed;
    z-index: var(--layer-popover);
    box-sizing: border-box;
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
    --room: calc(100vw - var(--rail-edge) - var(--safe-inline-end) - var(--space-2) * 2);
    inset-inline-start: calc(var(--rail-edge) + var(--space-2));
    inline-size: min(calc(var(--space-16) * 4 + var(--space-8)), var(--room));
    max-block-size: calc(var(--viewport-block-size) - var(--space-2) * 2);
    padding: var(--space-3) var(--space-4);
    overflow-y: auto;
    border: var(--border-thin) solid var(--border-strong);
    border-radius: var(--radius-panel);
    /* Opaque always: the panel can sit over a live remote display (MAT-008). */
    background: var(--surface-base);
    color: var(--text);
    box-shadow: var(--elevation-2);
    font-size: var(--text-sm);
  }

  p,
  ul {
    margin: 0;
    padding: 0;
  }

  ul {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    list-style: none;
  }

  .line {
    display: flex;
    justify-content: space-between;
    gap: var(--space-3);
  }

  .heading {
    font-weight: var(--weight-medium);
  }

  .value {
    font-variant-numeric: tabular-nums;
    white-space: nowrap;
  }

  .name {
    display: flex;
    align-items: center;
    gap: var(--space-2);
  }

  .name i {
    flex: none;
    inline-size: var(--space-2);
    block-size: var(--space-2);
    border-radius: var(--radius-sm);
  }

  .track {
    display: flex;
    gap: var(--border-focus);
    block-size: var(--space-2);
    overflow: hidden;
    border-radius: var(--radius-sm);
    background: var(--surface-sunken);
  }

  .hub { background: var(--chart-series-1); }
  .compute { background: var(--chart-series-2); }
  .vpn_exit { background: var(--chart-series-3); }
  .inference { background: var(--chart-series-4); }
  .other { background: var(--chart-series-5); }

  .quiet {
    color: var(--text-secondary);
  }

  .notice.high {
    color: var(--status-warning-text);
  }

  .notice.reached {
    color: var(--status-down-text);
  }

  a {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding-block: var(--space-1);
    border-radius: var(--radius-sm);
    color: var(--accent);
    text-decoration: none;
  }
</style>
