<script lang="ts">
  import { useHub } from '$lib/hub/context';
  import { provideLocal } from './local.svelte';
  import { tick, untrack } from 'svelte';
  import type { ThreadsStore } from '$lib/agent-threads/store.svelte';
  import { isMac } from '$lib/platform/mac';
  import EmptyState from '$lib/states/EmptyState.svelte';
  import CodePage from '../chat/CodePage.svelte';
  import IconButton from '../kit/IconButton.svelte';
  import Tooltip from '../kit/Tooltip.svelte';
  import { chordText, MODE_SHORTCUT, parseChord, pressedIs } from '../palette/keys/keymap';
  import TopBand from '../shell/TopBand.svelte';
  import PlainChat from './plain/PlainChat.svelte';
  import { saveWindowMode, windowMode, type CodeMode } from './preference';

  const { store, onnodes, enabled = true, localProject = false, active = true }: { enabled?: boolean; active?: boolean; localProject?: boolean; store: ThreadsStore; onnodes: () => void } = $props();
  const mac = isMac(navigator.userAgent);
  const supported = mac || /\bLinux\b/.test(navigator.userAgent);
  const chord = parseChord(MODE_SHORTCUT);
  const shortcut = chord === null ? '' : chordText(chord, mac);
  const initialMode = untrack(() => !enabled || localProject ? 'code' : windowMode());
  let mode = $state<CodeMode>(initialMode);
  let chatOpened = $state(initialMode === 'chat');
  let selection = $state<{ model: string }>();
  const visible = $derived(enabled || chatOpened);
  if (supported) provideLocal(useHub().address.origin, (model) => {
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

<div class="modes" class:visible>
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
    <CodePage {localProject} {store} {onnodes} active={active && mode === 'code'} onModeSwitch={visible ? toggle : undefined} />
  </div>
  {#if chatOpened}
    <section class="chat" aria-label="Chat" hidden={mode !== 'chat'}>
      <TopBand clearsWindowControls>
        <h1>Chat</h1>
      </TopBand>
      {#if supported}
        <PlainChat {selection} />
      {:else}
        <EmptyState title="Local model chat is unavailable" line="The model address runs on macOS and Linux." />
      {/if}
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

  .switch :global(button[aria-pressed='true']) {
    box-shadow: inset 0 0 0 var(--border-thin) var(--border-subtle);
  }

  .inactive {
    opacity: 0;
  }

  .chat {
    position: absolute;
    inset: 0;
    inset-block-end: var(--phone-bar-block-size, 0px);
    display: flex;
    flex-direction: column;
    background: var(--surface-base);
  }

  .chat :global([data-code-band]),
  .modes.visible :global([data-code-page] .inbox [data-code-band]) {
    padding-inline-start: calc(var(--space-3) * 2 + var(--control-sm) + var(--code-mode-space));
  }

  .chat[hidden] {
    display: none;
  }

  h1 {
    margin: 0;
    font-size: var(--text-md);
    font-weight: var(--weight-medium);
  }
</style>
