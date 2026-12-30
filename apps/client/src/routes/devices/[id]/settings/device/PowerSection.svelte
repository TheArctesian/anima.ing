<script lang="ts">
  import { onMount } from 'svelte';
  import type { KeepAwake, KeepAwakeCalls } from '$lib/devices/keep-awake/api';
  import { describeKeepAwake, isPending, MODES } from '$lib/devices/keep-awake/keep-awake';
  import type { KeepAwakeMode } from '$lib/hub/generated/graphql';
  import { needsNewerHub, type HubResult } from '$lib/hub/hub';
  import SettingRow from '$lib/settings/SettingRow.svelte';
  import SettingsSection from '$lib/settings/SettingsSection.svelte';
  import { SECTIONS } from '../sections';

  interface Props {
    calls: KeepAwakeCalls;
    /** The daemon of the device sends nothing now, so its last state is old. */
    silent: boolean;
  }

  const { calls, silent }: Props = $props();

  /** The daemon follows a new mode after its next batch, so the state is read again for one minute. */
  const READ_AGAIN_MS = 5000;
  const READS = 12;

  let setting = $state.raw<KeepAwake | null>(null);
  let problem = $state<string | null>(null);
  let busy = $state(false);
  let reads = $state(0);

  function show(result: HubResult<KeepAwake | null>): void {
    if (result.ok) {
      setting = result.value;
      problem = null;
    } else {
      problem = needsNewerHub(result.error) ? 'Update the hub to use this setting.' : result.error.message;
    }
  }

  onMount(() => {
    void calls.read().then(show);
  });

  $effect(() => {
    if (setting === null || silent || busy || reads >= READS || !isPending(setting)) return;
    const timer = setTimeout(() => {
      void calls.read().then((result) => {
        reads += 1;
        // A choice made meanwhile has a newer answer.
        if (result.ok && !busy) setting = result.value;
      });
    }, READ_AGAIN_MS);
    return () => { clearTimeout(timer); };
  });

  // The select shows the stored mode, also after a refused change.
  async function choose(event: Event & { currentTarget: HTMLSelectElement }): Promise<void> {
    const select = event.currentTarget;
    busy = true;
    show(await calls.choose(select.value as KeepAwakeMode));
    busy = false;
    reads = 0;
    select.value = setting?.effective ?? 'NEVER';
  }
</script>

{#snippet hint()}
  <p class="hint state" aria-live="polite">{setting === null ? '' : describeKeepAwake(setting, silent)}</p>
{/snippet}
{#snippet message()}<p role="alert">{problem}</p>{/snippet}

<SettingsSection {...SECTIONS.power}>
  <SettingRow label="Keep awake" for="device-keep-awake" {hint} message={problem === null ? undefined : message}>
    <select
      id="device-keep-awake"
      value={setting?.effective ?? 'NEVER'}
      disabled={busy || setting === null || setting.state === null || setting.state === 'UNSUPPORTED'}
      onchange={(event) => void choose(event)}
    >
      {#each MODES as mode (mode.value)}
        <option value={mode.value}>{mode.label}</option>
      {/each}
    </select>
  </SettingRow>
</SettingsSection>

<style>
  /* Two lines are reserved, so a longer sentence does not move the rows below it (MOT-007). */
  .state {
    min-block-size: calc(2 * var(--text-sm) * var(--leading-tight));
  }
</style>
