<script lang="ts">
  import { onMount } from 'svelte';
  import { desktopVoiceShell, type TalkKey } from '$lib/desktop/voice/shell';
  import FormButton from '$lib/forms/FormButton.svelte';
  import Select from '$lib/forms/input/Select.svelte';
  import Switch from '$lib/forms/switch/Switch.svelte';
  import { useHub } from '$lib/hub/context';
  import SettingRow from '$lib/settings/SettingRow.svelte';
  import DownloadLine from './DownloadLine.svelte';
  import { speechModel } from './api';
  import { VoiceControl } from './voice.svelte';
  import { KEYS, notHearing, SPEECH_WORDS } from './voice';

  interface Props {
    /** Given by a test; the control of this Mac else. */
    control?: VoiceControl;
  }

  const { control: given }: Props = $props();
  // The control is fixed for the life of the rows.
  // svelte-ignore state_referenced_locally
  const control = given ?? new VoiceControl(desktopVoiceShell, speechModel(useHub()));
  onMount(() => control.watch());

  const status = $derived(control.status);
  const hearing = $derived(control.hearing);
  const on = $derived(status?.talk === true);
  const wrong = $derived(status !== null && on ? notHearing(status) : null);

  // The select shows the actual key, also after a refused change.
  async function choose(event: Event & { currentTarget: HTMLSelectElement }): Promise<void> {
    const select = event.currentTarget;
    await control.chooseKey(select.value as TalkKey);
    select.value = control.status?.key ?? 'option_space';
  }

  /** The switch follows the shell: it goes back when the change is refused. */
  function flip(next: boolean): false {
    void (next ? control.turnOn() : control.turnOff());
    return false;
  }
</script>

<SettingRow label="Talk from this Mac">
  {#snippet hint()}
    <p class="hint">
      {#if on || control.ready}The microphone is open only while you hold the key.{:else}Get the speech model and allow the microphone first.{/if}
    </p>
  {/snippet}
  <span class="key"><Select aria-label="Key to hold" value={status?.key ?? 'option_space'} disabled={status === null || control.busy} onchange={(event) => void choose(event)}>
    {#each KEYS as key (key.value)}<option value={key.value}>{key.label}</option>{/each}
  </Select></span>
  <Switch label="Talk from this Mac" checked={on} disabled={control.busy || (!on && !control.ready)} onchange={flip} />
  {#snippet message()}<p role="alert">{control.problem ?? wrong ?? ''}</p>{/snippet}
</SettingRow>

{#if status?.keyProblem === 'accessibility'}
  <SettingRow label="Accessibility">
    {#snippet hint()}<p class="hint">macOS needs this for a key that is one key alone.</p>{/snippet}
    <FormButton busy={control.busy} onclick={() => void control.openSettings('accessibility')}>Open System Settings</FormButton>
  </SettingRow>
{/if}

<SettingRow label="Speech model">
  {#snippet hint()}
    {#if hearing.kind === 'moving'}
      <DownloadLine words={hearing.words} part={hearing.part} />
    {:else}
      <p class="hint">{hearing.kind === 'ready' ? 'Parakeet by NVIDIA is ready. Licence CC-BY-4.0.' : SPEECH_WORDS}</p>
      {#if hearing.kind === 'failed'}<p class="hint" role="alert">{hearing.reason}</p>{/if}
    {/if}
  {/snippet}
  {#if hearing.kind === 'ready'}
    <FormButton busy={control.busy} onclick={() => void control.removeModel()}>Remove</FormButton>
  {:else if hearing.kind !== 'moving'}
    <FormButton busy={control.busy} onclick={() => void control.download()}>Download</FormButton>
  {/if}
</SettingRow>

<SettingRow label="Microphone">
  {#snippet hint()}
    <p class="hint">
      {#if status?.microphone === 'allowed'}
        Allowed. Audio stays on this Mac.
      {:else if status?.microphone === 'denied' || status?.microphone === 'restricted'}
        Off for Anima.
      {:else if status?.microphone === 'unavailable'}
        This build of Anima cannot use the microphone.
      {:else}
        macOS asks you one time.
      {/if}
    </p>
  {/snippet}
  {#if status?.microphone === 'denied' || status?.microphone === 'restricted'}
    <FormButton busy={control.busy} onclick={() => void control.openSettings('microphone')}>Open System Settings</FormButton>
  {:else if status?.microphone === 'not_asked'}
    <FormButton busy={control.busy} onclick={() => void control.askMicrophone()}>Allow microphone</FormButton>
  {/if}
</SettingRow>

<style>
  /* Wide enough for each key and the arrow, so a change of the key moves nothing (MOT-007). */
  .key {
    display: grid;
    inline-size: calc(var(--space-16) * 2);
  }
</style>
