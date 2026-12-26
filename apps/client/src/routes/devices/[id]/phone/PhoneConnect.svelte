<script lang="ts">
  import { PROTOCOL_ICONS } from '$lib/devices/actions/actions';
  import SplitButton from '$lib/forms/split/SplitButton.svelte';
  import type { SessionProtocol } from '$lib/sessions/tabs';
  import { actionWords, connectActions, headerLine, type HeaderDevice, type ProtocolAction } from '../header/header';
  import type { SettingsSection } from '../tabs/tabs';

  interface Props {
    device: HeaderDevice;
    onConnect: (protocol: SessionProtocol, button: HTMLElement) => void;
    onSettings: (section: SettingsSection | null) => void;
  }

  const { device, onConnect, onSettings }: Props = $props();
  const actions = $derived(connectActions(headerLine(device), device.name));

  function run(action: ProtocolAction, button: HTMLElement): void {
    if (action.section === null) onConnect(action.protocol, button);
    else onSettings(action.section);
  }
</script>

{#if actions !== null}
  <div class="connect">
    <SplitButton
      tone="primary"
      label={actions.main.mode === 'connect' ? '' : actionWords(actions.main)}
      icon={actions.main.mode === 'connect' ? PROTOCOL_ICONS[actions.main.protocol] : undefined}
      mainLabel={actions.main.label}
      menuLabel="More ways to connect to {device.name}"
      choices={actions.others.map((action) => ({ id: action.protocol, label: actionWords(action), spoken: action.label }))}
      onMain={(button) => run(actions.main, button)}
      onChoose={(choice, button) => {
        const action = actions.others.find((option) => option.protocol === choice.id);
        if (action) run(action, button);
      }}
    />
  </div>
{/if}

<style>
  .connect {
    max-inline-size: 100%;
    font-size: var(--text-sm);
  }

  .connect :global(.split) { max-inline-size: 100%; }
  .connect :global(button) { min-block-size: var(--target-min-touch); }

  .connect :global(.main) {
    justify-content: center;
    min-inline-size: var(--target-min-touch);
    block-size: auto;
    white-space: normal;
    overflow-wrap: anywhere;
  }

  .connect :global(.chevron) {
    flex: none;
    inline-size: var(--target-min-touch);
    block-size: auto;
    border: var(--border-thin) solid var(--border-strong);
    border-inline-start: 0;
    background: none;
    color: var(--text-secondary);
  }

  .connect :global(.chevron:hover) { background: var(--surface-hover); }

  .connect :global(.menu) {
    min-inline-size: min(12rem, 90vw);
    max-inline-size: 90vw;
    overflow-wrap: anywhere;
  }
</style>
