<script lang="ts">
  import Segmented from '$lib/forms/segmented/Segmented.svelte';
  import SettingRow from '$lib/settings/SettingRow.svelte';
  import { chatModeEnabled, setChatModeEnabled } from './preference';

  let enabled = $state(chatModeEnabled() ? 'on' : 'off');
  let problem = $state(false);

  function change(value: string): void {
    try {
      setChatModeEnabled(value === 'on');
      enabled = value;
      problem = false;
    } catch {
      problem = true;
    }
  }
</script>

<SettingRow label="Chat mode">
  {#snippet hint()}<p class="hint">Show the Code and Chat switch in the desktop Code top bar.</p>{/snippet}
  <Segmented label="Chat mode" options={[{ value: 'off', label: 'Off' }, { value: 'on', label: 'On' }]} value={enabled} onchange={change} />
  {#snippet message()}
    {#if problem}<p role="alert">Could not save the Chat mode setting.</p>{/if}
  {/snippet}
</SettingRow>
