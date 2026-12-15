<script lang="ts">
  import { cloud, type ExitHost, type Region } from '$lib/desktop/link/exit';
  import Input from '$lib/forms/input/Input.svelte';
  import Select from '$lib/forms/input/Select.svelte';
  import FormButton from '$lib/forms/FormButton.svelte';
  import CopyText from '$lib/forms/copy/CopyText.svelte';

  let regions = $state<Region[]>([]);
  let plans = $state<string[]>([]);
  let region = $state('');
  let plan = $state('');
  let name = $state('');
  let token = $state('');
  let ssh = $state('');
  let confirm = $state('');
  let busy = $state(false);
  let error = $state('');
  let host = $state<ExitHost>();
  let selected = $derived(regions.find((row) => row.id === region));

  async function run(action: 'regions' | 'plans' | 'create' | 'status' | 'destroy'): Promise<void> {
    if (busy) return;
    busy = true;
    error = '';
    try {
      if (action === 'regions') {
        const rows = await cloud<Region[]>({ action });
        regions = rows.sort((a, b) => a.country.localeCompare(b.country) || a.city.localeCompare(b.city));
      } else if (action === 'plans') {
        plan = '';
        plans = [];
        plans = await cloud<string[]>({ action, region });
        if (plans.length === 0) error = 'No supported plans available here.';
      } else {
        host = await cloud<ExitHost>({ action, token, name, region, plan, ssh, confirm });
        token = '';
      }
    } catch (reason) {
      error = typeof reason === 'string' ? reason : 'Check this order in Vultr before retrying.';
    } finally {
      confirm = '';
      busy = false;
    }
  }
</script>

<details>
  <summary>Vultr · Rent or manage a Linux node</summary>
  <fieldset disabled={busy}>
    <Input aria-label="Order name" placeholder="Order name, e.g. paris-1" bind:value={name} oninput={() => { host = undefined; confirm = ''; }} />
    <Input aria-label="Vultr API key" type="password" autocomplete="off" placeholder="Vultr API key" bind:value={token} />
    <div class="actions">
      <FormButton tabindex={0} aria-disabled={!token || !name} onclick={() => void run('status')}>Check order</FormButton>
      {#if regions.length === 0}
        <FormButton tabindex={0} onclick={() => void run('regions')}>Find locations</FormButton>
      {/if}
    </div>
    {#if host}
      <p>{host.region} · {host.plan} · {host.status}</p>
      <CopyText label="Instance ID" text={host.id} />
      {#if host.status !== 'deletion requested'}
        {#if host.main_ip && host.main_ip !== '0.0.0.0'}
          <CopyText label="Host for the SSH offer command" text={host.main_ip} />
          <p>Run deploy/exits/offer on your computer with this host and the Linux Link binary. Enter the device key and keep the SSH session open.</p>
        {/if}
        <p>Stopping the proxy leaves this node billable. To delete it, enter its instance ID and API key.</p>
        <Input aria-label="Confirm instance ID" placeholder="Instance ID to delete" bind:value={confirm} />
        <div><FormButton tabindex={0} tone="danger" aria-disabled={!token || confirm !== host.id} onclick={() => void run('destroy')}>Delete instance</FormButton></div>
      {/if}
    {:else if regions.length > 0}
      <Select aria-label="Country and city" bind:value={region} onchange={(event) => {
        region = event.currentTarget.value;
        if (region) void run('plans');
      }}>
        <option value="" disabled>Country and city</option>
        {#each regions as row (row.id)}<option value={row.id}>{row.country} · {row.city} ({row.id})</option>{/each}
      </Select>
      {#if plans.length > 0}
        <Select aria-label="Compute plan" bind:value={plan} onchange={() => { confirm = ''; }}>
          <option value="" disabled>Compute plan</option>
          {#each plans as id (id)}<option value={id}>{id}</option>{/each}
        </Select>
        <Input aria-label="Vultr SSH key ID" placeholder="Vultr SSH key ID" bind:value={ssh} />
        {#if plan && selected}
          <label><input type="checkbox" checked={confirm === 'accept-charges'} onchange={(event) => { confirm = event.currentTarget.checked ? 'accept-charges' : ''; }} />
            I accept Vultr’s charges for one {plan} instance in {selected.city} until I delete it.
          </label>
          <div><FormButton tabindex={0} aria-disabled={!name || !ssh || !token || confirm !== 'accept-charges'} onclick={() => void run('create')}>Rent instance</FormButton></div>
        {/if}
      {/if}
    {/if}
    {#if busy}<p role="status">Contacting Vultr…</p>{/if}
    {#if error}<p role="alert">{error}</p>{/if}
  </fieldset>
</details>

<style>
  fieldset { display: grid; gap: var(--space-3); min-inline-size: 0; padding: var(--space-3) 0; border: 0; margin: 0; }
  .actions { display: flex; flex-wrap: wrap; gap: var(--space-2); }
  summary { cursor: pointer; }
  p, label { margin: 0; color: var(--text-secondary); font-size: var(--text-sm); }
  [role='alert'] { color: var(--status-down); }
</style>
