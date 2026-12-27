<script lang="ts">
  import { onMount, tick } from 'svelte';
  import { goto } from '$app/navigation';
  import { resolve } from '$app/paths';
  import { desktopVoiceShell } from '$lib/desktop/voice/shell';
  import { placeNear } from '$lib/devices/actions/placement';
  import FormButton from '$lib/forms/FormButton.svelte';
  import { useHub } from '$lib/hub/context';
  import Icon from '$lib/icons/Icon.svelte';
  import { press } from '$lib/motion/roles/press';
  import { popover } from '$lib/motion/roles/transitions';
  import '$lib/devices/actions/actions.css';
  import { speechModel } from './api';
  import { VoiceControl } from './voice.svelte';
  import { keyLabel, notHearing } from './voice';
  import VoiceSetup from './VoiceSetup.svelte';

  interface Props {
    /** The device of the page. The button shows only where it is this Mac (VOC-046). */
    deviceId: string;
    /** Given by a test; the control of this Mac else. */
    control?: VoiceControl;
  }

  const { deviceId, control: given }: Props = $props();
  const id = $props.id();
  // The control is fixed for the life of the button.
  // svelte-ignore state_referenced_locally
  const control = given ?? new VoiceControl(desktopVoiceShell, speechModel(useHub()));
  onMount(() => control.watch());

  const status = $derived(control.status);
  const on = $derived(status?.talk === true);
  const wrong = $derived(status === null ? null : notHearing(status));
  const title = $derived(on ? 'Talk to this Mac' : 'Set up voice on this Mac');
  let open = $state(false);
  let root = $state<HTMLElement>();
  let button = $state<HTMLButtonElement>();
  let panel = $state<HTMLElement>();

  function place(): void {
    if (panel) placeNear(() => button)(panel);
  }

  // eslint-disable-next-line svelte/no-navigation-without-resolve -- the path comes from resolve(); only the section anchor is added
  const settings = (): Promise<void> => goto(`${resolve('/settings')}#settings-voice`);

  // The sidebar has its own stacking context and can cover the panel at large text sizes.
  function reveal(node: HTMLElement): () => void {
    node.showPopover?.();
    placeNear(() => button)(node);
    const watch = new ResizeObserver(place);
    watch.observe(node);
    return () => watch.disconnect();
  }

  async function toggle(): Promise<void> {
    open = !open;
    if (!open) return;
    await tick();
    if (open) panel?.querySelector<HTMLButtonElement>('header button')?.focus({ preventScroll: true });
  }

  function close(): void {
    open = false;
    button?.focus();
  }

  function onKeydown(event: KeyboardEvent): void {
    if (event.key === 'Escape' && open) close();
  }

  function onOutside(event: PointerEvent | FocusEvent): void {
    if (open && !(event.target instanceof Node && root?.contains(event.target) === true)) open = false;
  }
</script>

<svelte:window onscroll={place} onresize={place} />
<svelte:document onfocusin={onOutside} onpointerdown={onOutside} onkeydown={onKeydown} />

{#if control.device === deviceId && status !== null}
  <span class="voice" bind:this={root}>
    <button
      type="button"
      class="device-action"
      tabindex="0"
      bind:this={button}
      {title}
      aria-label={title}
      aria-haspopup="dialog"
      aria-expanded={open}
      aria-controls="{id}-panel"
      onclick={() => void toggle()}
      {@attach press()}
    >
      <Icon name="carbon:microphone" size="sm" />{#if !on}<Icon name="carbon:add" size="sm" />{/if}
    </button>
    {#if open}
      <div class="place" popover="manual" bind:this={panel} transition:popover={{ from: button }} {@attach reveal}>
      <div class="panel" id="{id}-panel" role="dialog" aria-label={title}>
        <header>
          <Icon name="carbon:microphone" size="sm" /><span>{title}</span>
          <FormButton tone="ghost" size="sm" icon="carbon:close" label="Close" onclick={close} />
        </header>
        {#if on}
          <div class="say">
            <p class="how">Hold <kbd>{keyLabel(status.key)}</kbd> in any app and speak.</p>
            <p>Your words show at the bottom of the screen. Esc stops a request. Anima cannot press anything yet.</p>
            {#if wrong !== null}<p class="wrong" role="status">{wrong}</p>{/if}
          </div>
          <div class="foot">
            <FormButton fill onclick={() => void settings()}>Voice settings</FormButton>
          </div>
        {:else}
          <VoiceSetup {control} />
        {/if}
      </div>
      </div>
    {/if}
  </span>
{/if}

<style>
  .voice {
    display: inline-flex;
  }

  .voice .device-action {
    gap: 0;
  }

  /* Fixed, so nothing on the page moves (MOT-007); `placeNear` sets where, and keeps this padding from the window edge. */
  .place {
    position: fixed;
    inset: auto;
    margin: 0;
    border: 0;
    background: transparent;
    color: inherit;
    overflow: visible;
    z-index: var(--layer-popover);
    padding: var(--space-2);
  }

  /* Opaque: this is text to read, and the page under it would show through a glass panel. */
  .panel {
    box-sizing: border-box;
    inline-size: min(calc(var(--space-16) * 6 + var(--space-4)), calc(100vw - var(--space-4) * 2));
    max-block-size: calc(100vh - var(--space-8));
    overflow-y: auto;
    background: var(--surface-overlay);
    box-shadow: var(--elevation-3);
    border: var(--border-thin) solid var(--border-strong);
    border-radius: var(--radius-md);
    white-space: normal;
    text-align: start;
  }

  header {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    padding: var(--space-2) var(--space-2) var(--space-2) var(--space-4);
    border-block-end: var(--border-thin) solid var(--border-subtle);
    font-weight: var(--weight-medium);
  }

  header span {
    flex: 1;
  }

  .say {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    padding: var(--space-4);
  }

  p {
    margin: 0;
    color: var(--text-secondary);
    font-size: var(--text-sm);
  }

  .how {
    color: var(--text);
    font-size: var(--text-md);
  }

  .wrong {
    color: var(--status-down-text);
  }

  kbd {
    padding: 0 var(--space-2);
    border: var(--border-thin) solid var(--border-strong);
    border-radius: var(--radius-sm);
    font-family: var(--font-mono);
    font-size: var(--text-sm);
  }

  .foot {
    display: grid;
    padding: 0 var(--space-4) var(--space-4);
  }
</style>
