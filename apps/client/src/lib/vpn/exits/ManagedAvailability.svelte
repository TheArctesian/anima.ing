<script lang="ts">
  import { managedVpnAvailability } from '$lib/desktop/link/exit';
  import { onMount } from 'svelte';
  import FormButton from '$lib/forms/FormButton.svelte';

  const { provider }: { provider: boolean } = $props();
  let checking = $state(false);
  let message = $state('');
  async function check(): Promise<void> {
    checking = true;
    const unavailable = 'Could not verify availability. Check your Anima account sign-in.';
    try {
      const result = await managedVpnAvailability();
      if (result.version !== 1) throw new Error();
      switch (result.reason) {
        case 'capacity_unconfigured': message = 'Managed VPN capacity is not configured yet.'; break;
        case 'plan_ineligible': message = 'This account plan does not include managed VPN servers.'; break;
        case 'hub_unavailable': message = 'Your hosted hub is unavailable.'; break;
        default: message = unavailable;
      }
    } catch { message = unavailable; }
    finally { checking = false; }
  }
  onMount(() => { void check(); });
</script>

<section>
  <div>
    <strong>Anima Cloud</strong>
    <p role="status">{checking ? 'Checking managed VPN availability…' : message}</p>
    {#if provider}<small>Locations below use your own provider account and separate billing.</small>{/if}
  </div>
  <FormButton size="sm" disabled={checking} onclick={() => void check()}>Refresh</FormButton>
</section>

<style>
  section {
    grid-column: 1 / -1;
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-3);
    align-items: center;
    justify-content: space-between;
    padding: var(--space-3);
    border-bottom: var(--border-thin) solid var(--border-subtle);
  }
  div { flex: 1 1 14rem; }
  p { margin: var(--space-1) 0; }
</style>
