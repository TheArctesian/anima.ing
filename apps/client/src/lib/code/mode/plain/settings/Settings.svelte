<script lang="ts">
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
  const label = $derived(chat.customized ? 'Chat settings, custom' : 'Chat settings');
  let open = $state(false);
  let root = $state<HTMLElement>();
  /** It opens under its button when there is room, so that it does not cover the message; else over it. */
  let under = $state(false);
  const ROOM_REM = 18;

  function toggle(): void {
    const rem = Number.parseFloat(getComputedStyle(document.documentElement).fontSize) || 16;
    under = root !== undefined && window.innerHeight - root.getBoundingClientRect().bottom > ROOM_REM * rem;
    open = !open;
  }

  /** The desktop composer can be narrower than the panel, especially with larger text. */
  function place(panel: HTMLElement): void {
    if (!root || getComputedStyle(panel).position !== 'fixed') return;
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
    if (getComputedStyle(panel).position === 'fixed' && !matchMedia('(pointer: coarse)').matches) {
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
  <span class="trigger" class:custom={chat.customized}>
    <Tooltip text={label}><IconButton {label} icon="sliders-horizontal" pressed={open} onclick={toggle} /></Tooltip>
  </span>
  {#if open}
    <div class="panel" class:under {@attach opened} role="dialog" aria-label="Chat settings" tabindex="-1" transition:popover={{ from: root }}>
      <label class="system">
        System prompt
        <textarea rows="4" maxlength={MAX_SYSTEM} bind:value={chat.system} {disabled}
          placeholder="Instructions for every reply in this chat"></textarea>
      </label>
      <label class="temperature">
        <span>Temperature<small>{chat.cloud ? `${chat.cloud.name} sets its own.` : 'Lower values make replies more predictable.'}</small></span>
        <span class="choice">
          <select bind:value={chat.temperature} disabled={disabled || chat.cloud !== undefined}>
            <option value={null}>Default</option>
            {#each levels as level (level)}
              <option value={level}>{level.toFixed(1)}</option>
            {/each}
          </select>
          <CodeIcon name="chevron-down" />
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
    position: absolute;
    z-index: var(--layer-popover);
    inset-block-end: calc(100% + var(--space-2));
    inset-inline-start: 0;
    box-sizing: border-box;
    inline-size: min(24rem, 80vw);
    border: var(--border-thin) solid var(--border-subtle);
    border-radius: var(--space-3);
    background: var(--surface-raised);
    box-shadow: var(--elevation-2);
    color: var(--text);
    font-size: var(--code-text-small);
  }

  .panel.under { inset-block: calc(100% + var(--space-2)) auto; }

  @media (width >= 40rem) {
    .panel, .panel.under {
      position: fixed;
      inset-block: var(--settings-top) auto;
      inset-inline-start: var(--settings-left);
      max-block-size: calc(100dvh - var(--space-4));
      margin-block-end: var(--space-2);
      overflow: auto;
    }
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

  .choice:hover { background: var(--surface-hover); }

  .choice:has(:focus-visible) {
    outline: var(--border-focus) solid var(--focus-ring);
  }

  select {
    padding: var(--space-1) var(--space-6) var(--space-1) var(--space-2);
    cursor: pointer;
  }

  .choice :global(.code-icon) {
    position: absolute;
    inset-inline-end: var(--space-2);
    inline-size: var(--code-icon-small);
    block-size: var(--code-icon-small);
    color: var(--text-secondary);
    pointer-events: none;
  }
</style>
