<script lang="ts">
  import { managedVpnAvailability, type VpnOffer, type VpnReview } from '$lib/desktop/link/exit';
  import ManagedOrder from './ManagedOrder.svelte';
  import type { LinkDevice } from '$lib/link/api';
  import { onMount } from 'svelte';
  import FormButton from '$lib/forms/FormButton.svelte';

  let { region, origin, nodes, connect, active, locked }: {
    region?: string; origin: string; nodes: readonly LinkDevice[]; connect: (key: string) => Promise<void>;
    active: string; locked: boolean;
  } = $props();
  let review = $state<VpnReview>();
  const labels = { managed: 'Anima Cloud', byoc: 'Connected cloud', owned: 'Your hardware' };
  let offers = $state<VpnOffer[]>([]);
  let local = $derived(offers.filter(o => !region || o.region === region));
  let timer: ReturnType<typeof setTimeout>;
  let disposed = false;
  let checking = $state(false);
  let message = $state('');
  async function check(): Promise<void> {
    if (checking) return;
    clearTimeout(timer);
    offers = [];
    review = undefined;
    checking = true;
    const unavailable = 'Could not verify availability. Check your Anima account sign-in.';
    try {
      const result = await managedVpnAvailability();
      if (result.version !== 1) throw new Error();
      if (disposed) return;
      switch (result.reason) {
        case 'observed': {
          const remaining = result.expires_at * 1000 - Date.now();
          if (result.can_order !== false || !(remaining > 0 && remaining <= 300000)) {
            message = 'Availability expired. Refresh to check again.';
            break;
          }
          offers = result.offers;
          review = result.vpn_review;
          message = '';
          timer = setTimeout(() => {
            offers = [];
            review = undefined;
            message = 'Availability expired. Refresh to check again.';
          }, remaining);
          break;
        }
        case 'refresh_required': message = 'Availability expired. Refresh to check again.'; break;
        case 'no_match': message = 'No matching VPN plans.'; break;
        case 'inventory_unavailable': message = 'Inventory unavailable. Try refreshing.'; break;
        case 'capacity_unconfigured': message = 'Managed VPN capacity is not configured yet.'; break;
        case 'plan_ineligible': message = 'This account plan does not include managed VPN servers.'; break;
        case 'hub_unavailable': message = 'Your hosted hub is unavailable.'; break;
        default: message = unavailable;
      }
    } catch { message = unavailable; }
    finally { checking = false; }
  }
  onMount(() => { void check(); return () => { disposed = true; clearTimeout(timer); }; });
</script>

<section>
  <div>
    <strong>Anima Cloud</strong>
    <p role="status">
      {#if checking}Checking managed VPN availability…
      {:else if message}{message}
      {:else if !local.length}No matching VPN plans here.
      {:else}{local.filter(o => o.stock === 'available').length} of {local.length} plans available{review ? '' : ' · View only'}
      {/if}
    </p>
  </div>
  <FormButton size="sm" disabled={checking} onclick={() => void check()}>Refresh</FormButton>
  {#if region}
    {#each local as offer (offer.id)}
      <article>
        <strong>{labels[offer.model]} · {offer.stock}</strong>
        <p>{offer.cpu} CPU · {offer.memory_mib} MiB RAM · {offer.disk_gib} GiB disk</p>
        {#if offer.monthly_usd_cents != null}
          <small>USD ${(offer.monthly_usd_cents / 100).toFixed(2)}/month</small>
        {/if}
      </article>
    {/each}
  {/if}
  <ManagedOrder {origin} {nodes} {connect} {active} {locked} {review} offer={local.find(o => o.id === review?.selection.offer)} />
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
  article { flex-basis: 100%; }
  div { flex: 1 1 14rem; }
  p { margin: var(--space-1) 0; }
</style>
