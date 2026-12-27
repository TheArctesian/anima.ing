<script lang="ts">
  import { showDeletePage } from '$lib/desktop/cloud/shell';
  import FormButton from '$lib/forms/FormButton.svelte';
  import SettingRow from '$lib/settings/SettingRow.svelte';
  import AccountAlert from './AccountAlert.svelte';

  // The account page asks for the confirmation, names the day and can undo it; the app only opens it (R-701, M3-11).
  let busy = $state(false);
  let problem = $state('');

  async function open(): Promise<void> {
    if (busy) return;
    busy = true;
    problem = '';
    const shown = await showDeletePage();
    busy = false;
    if (!shown.ok) problem = 'The account page did not open. Try again.';
  }
</script>

<SettingRow label="Anima.ing account">
  {#snippet hint()}<p class="hint">Deletes your account and its hosted hubs. You confirm on the next page.</p>{/snippet}
  <FormButton reflow tone="danger" {busy} onclick={() => void open()}>Delete account</FormButton>
  {#snippet message()}{#if problem !== ''}<AccountAlert>{problem}</AccountAlert>{/if}{/snippet}
</SettingRow>
