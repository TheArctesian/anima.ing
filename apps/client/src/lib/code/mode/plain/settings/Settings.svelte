<script lang="ts">
  import { MediaQuery } from 'svelte/reactivity';
  import { menuPlace } from '../../../kit/menu';
  import { popover } from '$lib/motion/roles/transitions';
  import CodeIcon from '../../../icons/CodeIcon.svelte';
  import IconButton from '../../../kit/IconButton.svelte';
  import Tooltip from '../../../kit/Tooltip.svelte';
  import type { PlainConversation } from '../chat.svelte';
  import { MAX_SYSTEM } from '../record';

  const { chat }: { chat: PlainConversation } = $props();
  const disabled = $derived(chat.pending !== null || chat.cancelling || chat.historyBlocked);
  const levels = Array.from({ length: 21 }, (_, index) => index / 10);
  // The saved local temperature stays in the draft while a cloud model manages its own.
  const custom = $derived(chat.system.trim() !== '' || (!chat.cloud && chat.temperature !== null));
  const label = $derived(custom ? 'Chat settings, custom' : 'Chat settings');
  let open = $state(false);
  let root = $state<HTMLElement>();
  const systemId = $props.id();
  const compact = new MediaQuery('(width < 40rem)');

  /** Keep the panel outside the scrolling composer, including when the keyboard reduces its height. */
  function place(panel: HTMLElement): void {
    if (!root || compact.current) return;
    const gap = Number.parseFloat(getComputedStyle(panel).marginBlockEnd) || 0;
    const spot = menuPlace(
      root.getBoundingClientRect(),
      { width: panel.offsetWidth, height: panel.offsetHeight },
      { width: document.documentElement.clientWidth - gap, height: document.documentElement.clientHeight - gap },
      { side: 'below', align: 'start', gap },
    );
    panel.style.setProperty('--settings-left', String(spot.left) + 'px');
    panel.style.setProperty('--settings-top', String(spot.top) + 'px');
  }

  function opened(panel: HTMLElement): void {
    place(panel);
    // A desktop dialog starts at the first field. A touch opening should not summon the software keyboard.
    if (!matchMedia('(any-pointer: coarse)').matches) {
      panel.querySelector<HTMLTextAreaElement>('textarea:enabled')?.focus();
    }
  }

  function resize(): void {
    const panel = root?.querySelector<HTMLElement>('[role="dialog"]');
    if (open && panel) place(panel);
  }

  function close(): void {
    open = false;
    root?.querySelector('button')?.focus();
  }

  function onkeydown(event: KeyboardEvent): void {
    if (event.key !== 'Escape' || !open) return;
    event.preventDefault();
    event.stopPropagation();
    close();
  }
</script>

<svelte:window onresize={resize} />
<svelte:document onpointerdown={(event) => { if (open && event.target instanceof Node && root?.contains(event.target) === false) open = false; }} />

<!-- svelte-ignore a11y_no_static_element_interactions -->
<span class="root" bind:this={root} {onkeydown} onfocusout={(event) => { if (event.relatedTarget instanceof Node && root?.contains(event.relatedTarget) === false) open = false; }}>
  <span class="trigger" class:custom>
    <Tooltip text={label}><IconButton {label} icon="sliders-horizontal" pressed={open} onclick={() => (open = !open)} /></Tooltip>
  </span>
  {#if open}
    <div class="panel" {@attach opened} role="dialog" aria-label="Chat settings" tabindex="-1" transition:popover={{ from: root }}>
      <div class="system">
        <div class="heading">
          <label for={systemId}>System prompt</label>
          <span class="close"><IconButton label="Close Chat settings" icon="x" onclick={close} /></span>
        </div>
        <textarea id={systemId} rows="4" maxlength={MAX_SYSTEM} bind:value={chat.system} {disabled}
          placeholder={compact.current ? 'e.g. Be brief' : 'Instructions for every reply in this chat'}></textarea>
      </div>
      <label class="temperature">
        <span>Temperature<small>{chat.cloud ? `${chat.cloud.name} sets its own.` : 'Lower values make replies more predictable.'}</small></span>
        <span class="choice">
          {#if chat.cloud}
            <select disabled><option>Auto</option></select>
          {:else}
            <select bind:value={chat.temperature} {disabled}>
              <option value={null}>Default</option>
              {#each levels as level (level)}
                <option value={level}>{level.toFixed(1)}</option>
              {/each}
            </select>
            <CodeIcon name="chevron-down" />
          {/if}
        </span>
      </label>
    </div>
  {/if}
</span>

<style>
  .root,
  .trigger {
    display: inline-flex;
    position: relative;
  }

  /* A dot in the accent: this chat has settings of its own. */
  .custom::after {
    position: absolute;
    inset-block-start: var(--space-1);
    inset-inline-end: var(--space-1);
    inline-size: 0.375rem;
    block-size: 0.375rem;
    border-radius: var(--radius-pill);
    background: var(--accent);
    content: '';
    pointer-events: none;
  }

  .panel {
    position: fixed;
    z-index: var(--layer-popover);
    inset-block-start: var(--settings-top);
    inset-inline-start: var(--settings-left);
    max-block-size: calc(100dvh - var(--space-4));
    margin-block-end: var(--space-2);
    overflow: auto;
    box-sizing: border-box;
    inline-size: min(24rem, 100vw - var(--space-4));
    border: var(--border-thin) solid var(--border-subtle);
    border-radius: var(--space-3);
    background: var(--surface-raised);
    box-shadow: var(--elevation-2);
    color: var(--text);
    font-size: var(--code-text-small);
  }

  /* The fields have no fill and no frame: the panel is the one surface, and a line parts its two rows. */
  .system {
    display: block;
    padding: var(--space-3) var(--space-4);
    font-weight: var(--weight-medium);
  }

  .temperature {
    display: flex;
    gap: var(--space-3);
    align-items: center;
    justify-content: space-between;
    padding: var(--space-3) var(--space-2) var(--space-3) var(--space-4);
    border-block-start: var(--border-thin) solid var(--border-subtle);
    font-weight: var(--weight-medium);
  }

  small {
    display: block;
    color: var(--text-secondary);
    font-size: var(--code-text-meta);
    font-weight: var(--weight-regular);
  }

  textarea,
  select {
    border: 0;
    outline: none;
    background: none;
    color: var(--text);
    font: inherit;
    font-weight: var(--weight-regular);
  }

  textarea {
    display: block;
    box-sizing: border-box;
    inline-size: 100%;
    margin-block-start: var(--space-2);
    padding: 0;
    line-height: var(--code-composer-leading);
    resize: none;
  }

  textarea:focus-visible {
    outline: var(--border-focus) solid var(--focus-ring);
    outline-offset: var(--space-1);
    border-radius: var(--radius-md);
  }

  textarea::placeholder {
    color: var(--text-secondary);
    opacity: 1;
  }

  .choice {
    display: inline-flex;
    position: relative;
    flex: none;
    align-items: center;
    border-radius: var(--radius-md);
  }

  .choice:has(select:enabled):hover { background: var(--surface-hover); }

  .choice:has(:focus-visible) {
    outline: var(--border-focus) solid var(--focus-ring);
  }

  select {
    padding: var(--space-1) var(--space-6) var(--space-1) var(--space-2);
  }

  select:enabled { cursor: pointer; }

  select:only-child {
    padding-inline-end: var(--space-2);
    color: var(--text-secondary);
  }

  .choice :global(.code-icon) {
    position: absolute;
    inset-inline-end: var(--space-2);
    inline-size: var(--code-icon-small);
    block-size: var(--code-icon-small);
    color: var(--text-secondary);
    pointer-events: none;
  }

  .close { display: none; }

  @media (any-pointer: coarse), (width < 40rem) {
    .heading {
      display: flex;
      align-items: center;
      justify-content: space-between;
      gap: var(--space-1);
    }
    .close {
      display: flex;
      --code-control-dense: var(--target-min-touch);
    }
    select { min-block-size: var(--target-min-touch); }
  }

  @media (width < 40rem) {
    /* Follow the visible part of the screen while the phone keyboard moves it. */
    .panel {
      /* The shell releases the navigation inset when the keyboard opens. */
      --window-strip: var(--code-band);
      --visible: calc(var(--visual-block-size, 100dvh) - var(--phone-bar-block-size, 0px));
      --room: calc(var(--visible) - var(--window-strip) - var(--space-4));
      --top: var(--visual-block-start, 0px);
      inset-block: calc(var(--top) + var(--window-strip)) calc(100dvh - var(--visible) - var(--top));
      inset-inline: 0;
      margin: auto;
      block-size: fit-content;
      max-block-size: var(--room);
    }
    .system, .temperature { padding: var(--space-2); }
    textarea { max-block-size: max(var(--target-min-touch), calc(var(--room) * 0.21)); }

    @container conversation (width < 12rem) {
      /* Start below the mode switch so the title cannot peek above the panel. */
      .panel { margin-block-start: var(--space-1); }
      .system, .temperature { padding-block: var(--space-1); }
      textarea { margin-block-start: var(--space-1); }
    }
    .temperature {
      flex-wrap: wrap;
      gap: var(--space-1);
    }
    .temperature > span:first-child { flex: 1 1 10rem; }
  }
</style>
