<script lang="ts">
  import { composes } from '../composer/picker/keys';
  import type { Snippet } from 'svelte';
  import { popover } from '$lib/motion/roles/transitions';
  import CodeIcon from '../icons/CodeIcon.svelte';
  import type { CodeIconName } from '../icons/icons';
  import { menuPlace } from '../kit/menu';

  interface Props {
    /** The name of the choice: "Runs on". The trigger reads "Runs on: Any device" to a screen reader. */
    label: string;
    /** The words of the chosen value; empty shows `empty` in a quiet tone. */
    value: string;
    empty?: string;
    icon?: CodeIconName;
    /** A mark in place of the icon: a program's mark or a system's. */
    lead?: Snippet;
    /** Short words before the value, quiet: "on". */
    prefix?: string;
    invalid?: boolean;
    /** `listbox` for a list of choices; `dialog` for a panel of fields. */
    popup?: 'listbox' | 'dialog';
    /** The panel's width in steps of `--space-16`. */
    width?: number;
    open?: boolean;
    disabled?: boolean;
    /** Quiet words with no pill, for a choice at the foot of a sheet ("More"). */
    plain?: boolean;
    /** The side of the chip that the panel lines up with. */
    align?: 'start' | 'end';
    /** The panel; `close(back)` closes it, and `back` returns focus to the chip. */
    panel: Snippet<[(back: boolean) => void]>;
  }

  let { label, value, empty = 'Choose', icon, lead, prefix, invalid = false, popup = 'listbox', width = 4.5, open = $bindable(false), disabled = false, plain = false, align = 'start', panel }: Props = $props();
  const id = $props.id();
  let trigger = $state<HTMLButtonElement>();
  let surface = $state<HTMLElement>();

  function close(back: boolean): void {
    open = false;
    if (back) trigger?.focus();
  }

  /** A chip responds on the press, not on the release (apple-fluid-design); a key press comes as a click with no pointer. */
  function onpointerdown(event: PointerEvent): void {
    if (event.button !== 0 || disabled) return;
    event.preventDefault();
    if (open) close(false);
    else open = true;
  }

  function onclick(event: MouseEvent): void {
    if (event.detail !== 0) return;
    if (open) close(true);
    else open = true;
  }

  function ontriggerkey(event: KeyboardEvent): void {
    if (event.key !== 'ArrowDown' && event.key !== 'ArrowUp') return;
    event.preventDefault();
    open = true;
  }

  /** The options that can be chosen, in the order they show. */
  function options(): HTMLElement[] {
    return [...(surface?.querySelectorAll<HTMLElement>('[role="option"]:not([aria-disabled="true"])') ?? [])];
  }

  function onkeydown(event: KeyboardEvent): void {
    if (composes(event)) return;
    if (event.key === 'Escape') {
      event.preventDefault();
      event.stopPropagation();
      close(true);
      return;
    }
    if (event.key === 'Tab' && popup === 'listbox') {
      close(false);
      return;
    }
    const list = options();
    // In a search field Home and End move the caret.
    const typing = event.target instanceof HTMLInputElement && (event.key === 'Home' || event.key === 'End');
    if (list.length === 0 || typing || !['ArrowDown', 'ArrowUp', 'Home', 'End'].includes(event.key)) return;
    event.preventDefault();
    const at = list.indexOf(document.activeElement as HTMLElement);
    const next = event.key === 'Home' ? 0 : event.key === 'End' ? list.length - 1 : event.key === 'ArrowDown' ? (at + 1) % list.length : at <= 0 ? list.length - 1 : at - 1;
    list[next]?.focus();
  }

  function onOutside(event: PointerEvent): void {
    if (!open || !(event.target instanceof Node) || surface?.contains(event.target) === true || trigger?.contains(event.target) === true) return;
    close(false);
  }

  function place(node: HTMLElement): void {
    if (trigger === undefined) return;
    const spot = menuPlace(
      trigger.getBoundingClientRect(),
      { width: node.offsetWidth, height: node.offsetHeight },
      { width: document.documentElement.clientWidth, height: document.documentElement.clientHeight },
      { side: 'below', align, gap: Number.parseFloat(getComputedStyle(node).marginBlockStart) || 0 },
    );
    node.style.insetInlineStart = `${String(spot.left)}px`;
    node.style.insetBlockStart = `${String(spot.top)}px`;
    const first = node.querySelector<HTMLElement>('[data-autofocus]') ?? node.querySelector<HTMLElement>('[role="option"][aria-selected="true"]:not([aria-disabled="true"])') ?? options()[0];
    (first ?? node).focus();
  }
</script>

<svelte:document onpointerdown={onOutside} />

<!-- A choice as a chip that opens its list under it (THR-293; mockup code-bots version 8): the bot form and the start of a session share it. -->
<button
  type="button"
  class="chip"
  class:plain
  class:invalid
  class:quiet={value === ''}
  aria-label="{label}: {value === '' ? empty : value}"
  aria-haspopup={popup}
  aria-expanded={open}
  aria-controls="{id}-panel"
  {disabled}
  bind:this={trigger}
  {onpointerdown}
  {onclick}
  onkeydown={ontriggerkey}
>
  {#if lead}{@render lead()}{:else if icon !== undefined}<CodeIcon name={icon} />{/if}
  {#if prefix !== undefined}<span class="prefix">{prefix}</span>{/if}
  <span class="value">{value === '' ? empty : value}</span>
  <span class="caret"><CodeIcon name="chevron-down" /></span>
</button>
{#if open}
  <div
    class="panel"
    id="{id}-panel"
    role={popup === 'dialog' ? 'dialog' : 'presentation'}
    aria-label={popup === 'dialog' ? label : undefined}
    tabindex="-1"
    style:--panel-width={width}
    bind:this={surface}
    {onkeydown}
    transition:popover={{ from: trigger }}
    {@attach place}
  >
    {@render panel(close)}
  </div>
{/if}

<style>
  .chip {
    display: inline-flex;
    flex: none;
    gap: calc(var(--space-1) * 1.5);
    align-items: center;
    max-inline-size: 100%;
    min-block-size: var(--code-control);
    padding: 0 var(--space-2) 0 calc(var(--space-2) + var(--space-1) / 2);
    border: var(--border-thin) solid var(--border-strong);
    border-radius: var(--radius-pill);
    background: var(--surface-raised);
    color: var(--text);
    font: inherit;
    font-size: var(--code-text-body);
    cursor: pointer;
  }

  .chip :global(.code-icon) {
    flex: none;
    color: var(--code-quiet-text);
  }

  .chip:hover:not(:disabled),
  .chip[aria-expanded='true'] {
    background: var(--surface-hover);
  }

  .chip[aria-expanded='true'] {
    border-color: var(--accent);
    box-shadow: 0 0 0 var(--border-focus) var(--accent-tint);
  }

  .chip:focus-visible {
    outline: var(--border-focus) solid var(--focus-ring);
    outline-offset: var(--border-focus);
  }

  .plain {
    min-block-size: var(--code-control-dense);
    padding-inline: var(--space-2);
    border-color: transparent;
    background: none;
    color: var(--code-quiet-text);
  }

  .plain .value {
    font-weight: var(--weight-regular);
  }

  .plain:hover:not(:disabled),
  .plain[aria-expanded='true'] {
    border-color: transparent;
    box-shadow: none;
    background: var(--surface-hover);
    color: var(--text);
  }

  .chip.invalid {
    border-color: var(--status-down);
  }

  .chip:disabled {
    opacity: var(--opacity-disabled);
    cursor: not-allowed;
  }

  .prefix {
    color: var(--code-quiet-text);
  }

  .value {
    min-inline-size: 0;
    overflow: hidden;
    font-weight: var(--weight-medium);
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .quiet .value {
    color: var(--code-quiet-text);
    font-weight: var(--weight-regular);
  }

  .caret {
    display: inline-flex;
    margin-inline-start: calc(var(--space-1) * -0.5);
    opacity: var(--opacity-disabled);
  }

  .caret :global(.code-icon) {
    inline-size: var(--code-icon-small);
    block-size: var(--code-icon-small);
  }

  .panel {
    position: fixed;
    z-index: var(--layer-popover);
    display: flex;
    flex-direction: column;
    box-sizing: border-box;
    inline-size: min(calc(var(--space-16) * var(--panel-width)), calc(100vw - var(--space-8)));
    max-block-size: min(calc(var(--space-16) * 6.5), calc(100vh - var(--space-8)));
    margin-block-start: var(--code-offset);
    padding: var(--code-menu-pad);
    border: var(--border-thin) solid var(--border-strong);
    border-radius: var(--radius-md);
    background: var(--surface-overlay);
    box-shadow: var(--elevation-2);
    color: var(--text);
    font-size: var(--code-text-body);
    font-weight: var(--weight-regular);
    letter-spacing: normal;
    text-align: start;
  }

  .panel:focus-visible {
    outline: none;
  }
</style>
