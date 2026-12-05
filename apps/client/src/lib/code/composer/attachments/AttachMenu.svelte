<script lang="ts">
  import { tick } from 'svelte';
  import CodeIcon from '../../icons/CodeIcon.svelte';
  import { press } from '$lib/motion/roles/press';
  import Tooltip from '../../kit/Tooltip.svelte';
  import type { Can } from '../draft';

  interface Props {
    can: Can;
    onFiles: (files: readonly File[]) => void;
  }

  const { can, onFiles }: Props = $props();
  const id = $props.id();
  let host = $state<HTMLDivElement>();
  let panel = $state<HTMLDivElement>();
  let files = $state<HTMLInputElement>();
  let photos = $state<HTMLInputElement>();
  let open = $state(false);

  function close(returnFocus: boolean): void {
    open = false;
    if (returnFocus) host?.querySelector('button')?.focus();
  }

  async function toggle(): Promise<void> {
    if (!can.can) return;
    if (open) { close(true); return; }
    open = true;
    await tick();
    panel?.querySelector('button')?.focus();
  }

  function choose(input: HTMLInputElement | undefined): void {
    close(true);
    if (can.can) input?.click();
  }

  function chosen(event: Event & { currentTarget: HTMLInputElement }): void {
    const selected = [...(event.currentTarget.files ?? [])];
    event.currentTarget.value = '';
    if (selected.length > 0 && can.can) onFiles(selected);
  }

  function outside(event: PointerEvent): void {
    if (open && host !== undefined && !event.composedPath().includes(host)) close(false);
  }

  function key(event: KeyboardEvent): void {
    if (!open) return;
    if (event.key === 'Escape') {
      event.preventDefault();
      event.stopPropagation();
      close(true);
    } else if (event.key === 'ArrowDown' || event.key === 'ArrowUp') {
      event.preventDefault();
      const children = [...(panel?.querySelectorAll('button') ?? [])];
      const at = children.findIndex((button) => button === document.activeElement);
      children[(at + (event.key === 'ArrowDown' ? 1 : -1) + children.length) % children.length]?.focus();
    }
  }
</script>

<svelte:window onpointerdown={outside} />
<div class="attach-menu" bind:this={host} onfocusout={(event) => { if (!host?.contains(event.relatedTarget as Node | null)) close(false); }}>
  <input type="file" multiple hidden tabindex="-1" bind:this={files} onchange={chosen} />
  <input type="file" accept="image/*" multiple hidden tabindex="-1" bind:this={photos} onchange={chosen} />
  <Tooltip text={can.can ? 'Add to message' : can.reason}>
    <button class="trigger" type="button" aria-label={can.can ? 'Add to message' : `Add to message. ${can.reason}`}
      aria-expanded={open && can.can} aria-controls={open && can.can ? id : undefined} aria-disabled={!can.can}
      onclick={() => void toggle()} {@attach press()}><CodeIcon name="plus" /></button>
  </Tooltip>
  {#if open && can.can}
    <div class="choices" role="dialog" tabindex="-1" aria-label="Add to message" id={id} bind:this={panel} onkeydown={key}>
      <button type="button" onclick={() => choose(files)}><CodeIcon name="paperclip" />Files</button>
      <button type="button" onclick={() => choose(photos)}><CodeIcon name="image" />Photos</button>
    </div>
  {/if}
</div>

<style>
  .attach-menu { position: relative; flex: none; }
  .trigger {
    display: grid;
    place-items: center;
    inline-size: var(--code-composer-icon-button);
    block-size: var(--code-composer-icon-button);
    padding: 0;
    border: 0;
    border-radius: var(--radius-md);
    background: transparent;
    color: var(--code-quiet-text);
  }

  .trigger[aria-disabled='true'] { opacity: var(--opacity-disabled); }
  .trigger:hover:not([aria-disabled='true']), .trigger[aria-expanded='true'] { background: var(--surface-hover); color: var(--text); }
  .trigger:focus-visible { outline: var(--border-focus) solid var(--focus-ring); }

  .choices {
    position: absolute;
    inset-inline-start: 0;
    inset-block-end: calc(100% + var(--space-1));
    z-index: var(--layer-popover);
    display: grid;
    min-inline-size: 10rem;
    padding: var(--space-1);
    border: var(--border-thin) solid var(--code-composer-line);
    border-radius: var(--radius-md);
    background: var(--surface-raised);
    box-shadow: var(--elevation-2);
  }

  .choices button {
    display: flex;
    gap: var(--space-2);
    align-items: center;
    min-block-size: var(--control-sm);
    padding-inline: var(--space-2);
    border: 0;
    border-radius: var(--radius-sm);
    background: transparent;
    color: var(--text);
    font: inherit;
    text-align: start;
  }

  .choices button:hover { background: var(--surface-hover); }
  .choices button:focus-visible { outline: var(--border-focus) solid var(--focus-ring); }
</style>
