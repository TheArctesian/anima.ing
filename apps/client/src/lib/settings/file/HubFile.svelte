<script lang="ts">
  import FormButton from '$lib/forms/FormButton.svelte';
  import { useHub } from '$lib/hub/context';
  import SettingRow from '$lib/settings/SettingRow.svelte';
  import { applyHubSettings, exportHubSettings } from './hub-sync';

  const hub = useHub();
  let busy = $state(false);
  let outcome = $state('');
  let failed = $state(false);

  async function run(action: typeof applyHubSettings): Promise<void> {
    if (busy) return;
    busy = true;
    outcome = '';
    failed = false;
    try {
      outcome = await action(hub);
    } catch (error) {
      failed = true;
      outcome = error instanceof Error ? error.message : 'Could not apply the settings file.';
    } finally {
      if (action === applyHubSettings) window.dispatchEvent(new Event('anima-hub-settings-applied'));
      busy = false;
    }
  }
</script>

<SettingRow label="Shared hub settings" stacked>
  {#snippet hint()}
    <p>Notification defaults and data retention for {hub.address.origin}. Applying the file affects every device on this hub. Shorter retention periods can delete older records at the next daily run.</p>
  {/snippet}
  <FormButton aria-disabled={busy} onclick={() => run(exportHubSettings)}>Export hub settings</FormButton>
  <FormButton aria-disabled={busy} onclick={() => run(applyHubSettings)}>Apply hub settings</FormButton>
  {#snippet message()}
    <p role={failed ? 'alert' : 'status'}>{outcome}</p>
  {/snippet}
</SettingRow>
