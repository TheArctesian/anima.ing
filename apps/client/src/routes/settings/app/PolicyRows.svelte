<script lang="ts">
  import { cloudAccount } from '$lib/desktop/cloud/shell';
  import FormButton from '$lib/forms/FormButton.svelte';
  import SettingRow from '$lib/settings/SettingRow.svelte';
  import AccountAlert from './AccountAlert.svelte';

  // The app of a phone must reach its privacy policy and its support page (App Store guidelines 5.1.1(i) and 1.5).
  const PAGES = [
    { label: 'Privacy policy', url: 'https://www.anima.ing/privacy' },
    { label: 'Support', url: 'https://www.anima.ing/support' },
  ] as const;
  let problem = $state('');

  async function open(url: string): Promise<void> {
    const opened = await cloudAccount().openPage(url);
    problem = opened.ok ? '' : url;
  }
</script>

{#each PAGES as page (page.url)}
  <SettingRow label={page.label}>
    <FormButton reflow aria-label={`Open ${page.label}`} onclick={() => void open(page.url)}>Open</FormButton>
    {#snippet message()}{#if problem === page.url}<AccountAlert>The browser did not open. Visit {page.url}</AccountAlert>{/if}{/snippet}
  </SettingRow>
{/each}
