<script lang="ts">
  import { capabilities } from '$lib/platform/platform';
  import { useHub } from '$lib/hub/context';
  import { provideLocal } from './local.svelte';
  import { tick, untrack } from 'svelte';
  import type { ThreadsStore } from '$lib/agent-threads/store.svelte';
  import { isMac } from '$lib/platform/mac';
  import CodePage from '../chat/CodePage.svelte';
  import IconButton from '../kit/IconButton.svelte';
  import Tooltip from '../kit/Tooltip.svelte';
  import { chordText, MODE_SHORTCUT, parseChord, pressedIs } from '../palette/keys/keymap';
  import PlainChat from './plain/PlainChat.svelte';
  import { saveWindowMode, windowMode, type CodeMode } from './preference';

  const { store, onnodes, enabled = true, localProject = false, active = true }: { enabled?: boolean; active?: boolean; localProject?: boolean; store: ThreadsStore; onnodes: () => void } = $props();
  const mac = isMac(navigator.userAgent);
  const chord = parseChord(MODE_SHORTCUT);
  const shortcut = chord === null ? '' : chordText(chord, mac);
  const initialMode = untrack(() => !enabled || localProject ? 'code' : windowMode());
  let mode = $state<CodeMode>(initialMode);
  let chatOpened = $state(initialMode === 'chat');
  let selection = $state<{ model: string }>();
  const visible = $derived(enabled || chatOpened);
  provideLocal(useHub().address.origin, (model) => {
    selection = { model };
    void select('chat');
  });
  let control = $state<HTMLDivElement>();

  async function select(next: CodeMode): Promise<void> {
    if (mode === next) return;
    mode = next;
    if (next === 'chat') chatOpened = true;
    saveWindowMode(next);
    await tick();
    control?.querySelector<HTMLButtonElement>('[aria-pressed="true"]')?.focus();
  }

  $effect(() => { if (localProject) mode = 'code'; });

  function toggle(): void {
    void select(mode === 'code' ? 'chat' : 'code');
  }

  function onkeydown(event: KeyboardEvent): void {
    if (!visible || !active || event.defaultPrevented || event.isComposing || event.repeat || chord === null || !pressedIs(event, chord, mac)) return;
    if (document.querySelector('dialog[open], [aria-modal="true"]') !== null) return;
    if (event.target instanceof Element && event.target.closest('[data-code-terminal], [data-code-terminal-keys], .xterm') !== null) return;
    event.preventDefault();
    toggle();
  }
</script>

<svelte:window {onkeydown} />

<div class="modes" class:visible data-frameless-modes={visible && capabilities().framelessWindow ? '' : undefined}>
  {#if visible}
  <div class="switch" role="group" aria-label="Code and Chat modes" bind:this={control}>
    <Tooltip text="Chat ({shortcut})" side="below">
      <IconButton label="Chat mode" icon="messages-square" pressed={mode === 'chat'} onclick={() => void select('chat')} />
    </Tooltip>
    <Tooltip text="Code ({shortcut})" side="below">
      <IconButton label="Code mode" icon="code-xml" pressed={mode === 'code'} onclick={() => void select('code')} />
    </Tooltip>
  </div>
  {/if}
  <div class:inactive={mode === 'chat'} inert={mode === 'chat'} aria-hidden={mode === 'chat'}>
    <CodePage {localProject} {store} {onnodes} active={active && mode === 'code'} onScreen={active} onModeSwitch={visible ? toggle : undefined} />
  </div>
  {#if chatOpened}
    <section class="chat" aria-label="Chat" hidden={mode !== 'chat'}>
      <PlainChat {selection} />
    </section>
  {/if}
</div>

<style>
  .modes { position: relative; }

  .modes.visible {
    --code-mode-space: calc(var(--control-sm) * 2 + var(--space-4));

  }

  .switch {
    position: absolute;
    z-index: var(--layer-popover);
    inset-block-start: calc((var(--code-band) - var(--control-sm)) / 2);
    inset-inline-start: calc(var(--space-3) * 2 + var(--control-sm));
    display: flex;
    padding-inline: var(--space-1);
    border-radius: var(--radius-md);
    background: var(--surface-raised);
  }

  /* Keep all three full targets inside the minimum 208px dock at double text. */
  @media (width >= 48rem) {
    .modes.visible { --mode-inset: min(var(--space-3), 12px); }
    .visible :global(.corner) { inset-inline-start: calc(var(--mode-inset) + var(--border-thin)); }
    .switch {
      inset-inline-start: calc(var(--mode-inset) * 2 + var(--control-sm));
      padding-inline: min(var(--space-1), 4px);
    }
  }

  .switch :global(button[aria-pressed='true']) {
    box-shadow: inset 0 0 0 var(--border-thin) var(--border-subtle);
  }

  /* In a narrow frameless window the list, mode switch and three window buttons share one row.
     The control tokens grow with the text. Use touch targets here so all six still fit at 200%. */
  @media (width < 30rem) {
    [data-frameless-modes] :global(.corner) {
      --control-sm: var(--target-min-touch);

      inset-inline-start: var(--space-1);
    }

    [data-frameless-modes] .switch {
      --code-control-dense: var(--target-min-touch);

      inset-block-start: calc((var(--code-band) - var(--target-min-touch)) / 2);
      inset-inline-start: calc(var(--target-min-touch) + var(--space-1) * 2);
      padding-inline: 0;
    }

    [data-frameless-modes] .chat :global([data-switch-room] > [data-code-band]) {
      padding-inline: 0;
    }
  }

  .inactive {
    opacity: 0;
  }

  /* The menus and popups of Chat stand on the surface of its message box, with the same quiet line. */
  .chat {
    --surface-overlay: var(--surface-raised);
    --border-strong: var(--border-subtle);
    --code-composer-popup: var(--surface-raised);
    --code-composer-picker-surface: var(--surface-raised);

    position: absolute;
    inset: 0;
    display: flex;
    flex-direction: column;
    background: var(--surface-base);
  }

  .chat :global([data-switch-room] > [data-code-band]) {
    padding-inline-start: calc(var(--space-3) * 2 + var(--control-sm) + var(--code-mode-space));
  }

  /* Reserve the overlaid toggle and mode switch on the first line only. The
     node and history controls can then move below them as the type grows. */
  .modes.visible :global([data-code-page] > .inbox > [data-code-band]) {
    block-size: auto;
    padding-inline-start: var(--space-3);
    flex-wrap: wrap;
    gap: 0;
  }

  .modes.visible :global([data-code-page] > .inbox > [data-code-band])::before {
    content: '';
    flex: 0 0 calc(var(--space-3) + var(--control-sm) + var(--code-mode-space));
    block-size: var(--code-band);
  }

  .modes.visible :global([data-code-page] > .inbox > [data-code-band] > .middle) {
    flex-basis: max-content;
    flex-wrap: wrap;
    row-gap: var(--space-1);
  }

  .chat[hidden] {
    display: none;
  }
</style>
