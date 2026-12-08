<script lang="ts">
  import { capabilities } from '$lib/platform/platform';
  import SettingRow from './SettingRow.svelte';
  import HubFile from './file/HubFile.svelte';
  import { openSettingsFile, reloadSettingsFile } from './file/bridge';
  import { settingsFileState } from './file/state.svelte';

  let busy = $state(false);
  async function run(action: () => Promise<void>): Promise<void> {
    busy = true;
    try { await action(); settingsFileState.problem = ''; }
    catch (error) { settingsFileState.problem = error instanceof Error ? error.message : 'Settings could not be loaded.'; }
    finally { busy = false; }
  }
</script>

{#if capabilities().commandLine}
  <SettingRow label="Settings file">
    {#snippet hint()}
      <p class="hint">Edit appearance and hub settings in your configuration folder. Reload after editing.</p>
      {#if settingsFileState.path}<p class="hint"><code>{settingsFileState.path}</code></p>{/if}
    {/snippet}
    <button type="button" class="secondary" disabled={busy} onclick={() => run(openSettingsFile)}>Open settings file</button>
    <button type="button" class="secondary" disabled={busy} onclick={() => run(reloadSettingsFile)}>Reload settings</button>
    {#snippet message()}{#if settingsFileState.problem}<p role="alert">{settingsFileState.problem}</p>{/if}{/snippet}
  </SettingRow>
  <HubFile />
{/if}
