<script lang="ts">
  import { tick } from 'svelte';
  import type { ThreadsStore } from '$lib/agent-threads/store.svelte';
  import { isMac } from '$lib/platform/mac';
  import EmptyState from '$lib/states/EmptyState.svelte';
  import CodePage from '../chat/CodePage.svelte';
  import IconButton from '../kit/IconButton.svelte';
  import Tooltip from '../kit/Tooltip.svelte';
  import { chordText, MODE_SHORTCUT, parseChord, pressedIs } from '../palette/keys/keymap';
  import TopBand from '../shell/TopBand.svelte';
  import { saveWindowMode, windowMode, type CodeMode } from './preference';

  const { store, onnodes }: { store: ThreadsStore; onnodes: () => void } = $props();
  const mac = isMac(navigator.userAgent);
  const chord = parseChord(MODE_SHORTCUT);
  const shortcut = chord === null ? '' : chordText(chord, mac);
  let mode = $state<CodeMode>(windowMode());
  let control: HTMLDivElement;

  async function select(next: CodeMode): Promise<void> {
    if (mode === next) return;
    mode = next;
    saveWindowMode(next);
    await tick();
    control.querySelector<HTMLButtonElement>('[aria-pressed="true"]')?.focus();
  }

  function toggle(): void {
    void select(mode === 'code' ? 'chat' : 'code');
  }

  function onkeydown(event: KeyboardEvent): void {
    if (event.defaultPrevented || event.isComposing || event.repeat || chord === null || !pressedIs(event, chord, mac)) return;
    if (document.querySelector('dialog[open], [aria-modal="true"]') !== null) return;
    if (event.target instanceof Element && event.target.closest('[data-code-terminal], [data-code-terminal-keys], .xterm') !== null) return;
    event.preventDefault();
    toggle();
  }
</script>

<svelte:window {onkeydown} />

<div class="modes">
  <div class="switch" role="group" aria-label="Code and Chat modes" bind:this={control}>
    <Tooltip text="Chat ({shortcut})" side="below">
      <IconButton label="Chat mode" icon="messages-square" pressed={mode === 'chat'} onclick={() => void select('chat')} />
    </Tooltip>
    <Tooltip text="Code ({shortcut})" side="below">
      <IconButton label="Code mode" icon="code-xml" pressed={mode === 'code'} onclick={() => void select('code')} />
    </Tooltip>
  </div>
  <div class:inactive={mode === 'chat'} inert={mode === 'chat'} aria-hidden={mode === 'chat'}>
    <CodePage {store} {onnodes} active={mode === 'code'} onModeSwitch={toggle} />
  </div>
  {#if mode === 'chat'}
    <section class="chat" aria-label="Chat">
      <TopBand clearsWindowControls>
        <h1>Chat</h1>
      </TopBand>
      <EmptyState title="Assistant chat is coming later" line="Named assistants will appear here when Hermes Agent is connected." />
    </section>
  {/if}
</div>

<style>
  .modes {
    --code-mode-space: calc(var(--control-sm) * 2 + var(--space-4));

    position: relative;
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

  .switch :global(button[aria-pressed='true']) {
    box-shadow: inset 0 0 0 var(--border-thin) var(--border-subtle);
  }

  .inactive {
    opacity: 0;
  }

  .chat {
    position: absolute;
    inset: 0;
    display: flex;
    flex-direction: column;
    background: var(--surface-base);
  }

  .chat :global([data-code-band]),
  .modes :global([data-code-page] .inbox [data-code-band]) {
    padding-inline-start: calc(var(--space-3) * 2 + var(--control-sm) + var(--code-mode-space));
  }

  h1 {
    margin: 0;
    font-size: var(--text-md);
    font-weight: var(--weight-medium);
  }
</style>
