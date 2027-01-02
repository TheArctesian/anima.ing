<script lang="ts">
  import { tick } from 'svelte';
  import FormButton from '$lib/forms/FormButton.svelte';
  import { nextIndex } from '$lib/forms/split/split';
  import Icon from '$lib/icons/Icon.svelte';
  import type { IconName } from '$lib/icons/icons';
  import { breakpoint } from '$lib/motion/tokens';
  import { popover } from '$lib/motion/roles/transitions';
  import { lengthInPx, portal } from '$lib/sessions/strip/menu/anchor';
  import { placeAtEnd } from './placement';

  export interface RowAction {
    readonly label: string;
    readonly icon: IconName;
    readonly danger?: boolean;
    readonly run: () => void;
  }

  /** The actions of one row, behind the three dots at its end. */
  const { name, actions }: { name: string; actions: readonly RowAction[] } = $props();
  let open = $state(false);
  let root = $state<HTMLElement>();
  let menu = $state<HTMLElement>();
  let anchored = 0;
  const trigger = () => root?.querySelector('button') ?? undefined;
  const items = () => [...(menu?.querySelectorAll<HTMLButtonElement>('[role="menuitem"]') ?? [])];

  function place(node: HTMLElement): void {
    const control = trigger()?.getBoundingClientRect();
    if (control === undefined) return;
    anchored = control.top;
    const rootFontPx = Number.parseFloat(getComputedStyle(document.documentElement).fontSize);
    const pixels = (token: string) => lengthInPx(getComputedStyle(node).getPropertyValue(token), rootFontPx) ?? 0;
    const bar = window.innerWidth < breakpoint.compact.maxPx ? pixels('--measured-phone-bar') : 0;
    const { left, top } = placeAtEnd(control, node.getBoundingClientRect(), { width: window.innerWidth, height: window.innerHeight - bar }, pixels('--space-2'));
    node.style.left = `${String(left)}px`;
    node.style.top = `${String(top)}px`;
  }

  async function toggle(): Promise<void> {
    open = !open;
    await tick();
    items()[0]?.focus({ preventScroll: true });
  }

  function close(back: boolean): void {
    open = false;
    if (back) trigger()?.focus({ preventScroll: true });
  }

  /** The menu does not follow its row, so it closes when the row moves. A scroll that ended before the menu opened moves nothing. */
  function moved(): void {
    if (open && trigger()?.getBoundingClientRect().top !== anchored) close(menu?.contains(document.activeElement) ?? false);
  }

  function key(event: KeyboardEvent): void {
    if (event.key === 'Escape' || event.key === 'Tab') {
      event.preventDefault();
      event.stopPropagation();
      close(true);
      return;
    }
    const all = items();
    const next = nextIndex(event.key, all.findIndex((item) => item === document.activeElement), all.length);
    if (next === null) return;
    event.preventDefault();
    all[next]?.focus();
  }

  function outside(event: PointerEvent): void {
    if (open && event.target instanceof Node && !menu?.contains(event.target) && !root?.contains(event.target)) close(false);
  }

  function choose(action: RowAction): void {
    close(true);
    action.run();
  }
</script>

<svelte:document onpointerdown={outside} onscrollcapture={moved} />
<svelte:window onresize={moved} />

<span class="root" bind:this={root}>
  <FormButton tone="ghost" icon="carbon:overflow-menu-vertical" label="Actions for {name}" aria-haspopup="menu" aria-expanded={open} onclick={() => void toggle()} />
</span>
{#if open}
  <div class="popup" role="menu" tabindex="-1" aria-label="Actions for {name}" bind:this={menu} onkeydown={key}
    transition:popover={{ from: trigger() }} {@attach portal} {@attach place}>
    {#each actions as action (action.label)}
      <button type="button" role="menuitem" tabindex="-1" class:danger={action.danger} onclick={() => { choose(action); }}>
        <Icon name={action.icon} size="sm" />{action.label}
      </button>
    {/each}
  </div>
{/if}

<style>
  .root { position: relative; z-index: var(--layer-sticky); display: inline-flex; }

  .popup {
    position: fixed;
    z-index: var(--layer-popover);
    display: flex;
    flex-direction: column;
    min-inline-size: calc(var(--space-16) * 2.75);
    padding: var(--space-1);
    border: var(--border-thin) solid var(--border-strong);
    border-radius: var(--radius-control);
    background: var(--surface-overlay);
    box-shadow: var(--elevation-2);
    font-size: var(--text-sm);
  }

  .popup button {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    min-block-size: var(--control-md);
    padding-inline: var(--space-3);
    border: 0;
    border-radius: var(--radius-md);
    background: none;
    color: var(--text);
    font: inherit;
    text-align: start;
    cursor: pointer;
  }

  .popup button:is(:hover, :focus-visible) { background: var(--surface-hover); }

  .popup button:focus-visible {
    outline: var(--border-focus) solid var(--focus-ring);
    outline-offset: calc(var(--border-focus) * -1);
  }

  .popup .danger { color: var(--status-down-text); }

  @media (max-width: 767.98px) {
    .popup button { min-block-size: var(--target-min-touch); }
  }
</style>
