<script lang="ts">
  import { cloud, type ExitHost } from '$lib/desktop/link/exit';
  import Input from '$lib/forms/input/Input.svelte';
  import Select from '$lib/forms/input/Select.svelte';
  import FormButton from '$lib/forms/FormButton.svelte';
  import CopyText from '$lib/forms/copy/CopyText.svelte';

  import { onMount } from 'svelte';
  import type { Location } from './locations';
  let plans = $state<string[]>([]);
  let plan = $state('');
  let name = $state('');
  let token = $state('');
  let { enroll, created, canRent, selected, ordering = $bindable(false) }: {
    canRent: boolean;
    selected: Location | undefined;
    ordering: boolean;
    enroll: (name: string) => Promise<string>;
    created: (name: string) => void;
  } = $props();
  let confirm = $state('');
  let busy = $state(false);
  let error = $state('');
  let host = $state<ExitHost>();
  let region = $derived(selected?.id ?? '');
  onMount(() => {
    if (!region) return;
    const city = selected?.city.toLowerCase().replace(/[^a-z0-9]+/g, '-').slice(0, 25);
    name = (city || region) + '-' + crypto.randomUUID().slice(0, 6);
    void run('plans');
  });

  async function run(action: 'plans' | 'create' | 'status' | 'destroy'): Promise<void> {
    if (busy) return;
    busy = true;
    error = '';
    try {
      if (action === 'plans') {
        plan = '';
        plans = [];
        plans = await cloud<string[]>({ action, region });
        if (plans.length === 0) error = 'No supported plans available here.';
      } else {
        ordering = true;
        const label = `exit-${region}-${name}-${crypto.randomUUID().slice(0, 8)}`;
        const invite = action === 'create' ? await enroll(label) : '';
        host = await cloud<ExitHost>({ action, token, name, region, plan, invite, confirm });
        if (action === 'create') created(label);
        if (action === 'destroy') created('');
        token = '';
      }
    } catch (reason) {
      error = typeof reason === 'string' ? reason : 'Check this order in Vultr before retrying.';
    } finally {
      confirm = '';
      ordering = false;
      busy = false;
    }
  }
</script>

<fieldset disabled={busy}>
  {#if selected}<b>{selected.flag} {selected.city}, {selected.nation}</b>{/if}
  {#if canRent || !selected || host}
    <Input aria-label="Order name" placeholder="Order name" bind:value={name} oninput={() => { host = undefined; confirm = ''; }} />
    <Input aria-label="Vultr API key" type="password" autocomplete="off" placeholder="Vultr API key" bind:value={token} />
    {#if !selected}
      <FormButton tabindex={0} aria-disabled={!token || !name} onclick={() => void run('status')}>Check order</FormButton>
    {/if}
    {#if host}
      <p>{host.region} · {host.plan} · {host.status}</p>
      <CopyText label="Instance ID" text={host.id} />
      {#if host.status !== 'deletion requested'}
        <p>Disconnecting leaves this node billable. To delete it, enter its instance ID and API key.</p>
        <Input aria-label="Confirm instance ID" placeholder="Instance ID to delete" bind:value={confirm} />
        <div><FormButton tabindex={0} tone="danger" aria-disabled={!token || confirm !== host.id} onclick={() => void run('destroy')}>Delete instance</FormButton></div>
      {/if}
    {:else if canRent && selected}
      {#if plans.length > 0}
        <Select aria-label="Compute plan" bind:value={plan} onchange={() => { confirm = ''; }}>
          <option value="" disabled>Compute plan</option>
          {#each plans as id (id)}<option value={id}>{id}</option>{/each}
        </Select>
        {#if plan && selected}
          <label><input type="checkbox" checked={confirm === 'accept-charges'} onchange={(event) => { confirm = event.currentTarget.checked ? 'accept-charges' : ''; }} />
            I accept Vultr’s charges for one {plan} instance in {selected.city} until I delete it.
          </label>
          <div><FormButton tabindex={0} aria-disabled={!/^[a-z0-9-]{1,40}$/.test(name) || !token || confirm !== 'accept-charges'} onclick={() => void run('create')}>Rent and connect</FormButton></div>
        {/if}
      {/if}
    {/if}
  {/if}
  {#if busy}<p role="status">Checking order…</p>{/if}
  {#if error}<p role="alert">{error}</p>{/if}
</fieldset>

<style>
  fieldset { display: grid; gap: var(--space-3); min-inline-size: 0; padding: var(--space-3) 0; border: 0; margin: 0; }

  p, label { margin: 0; color: var(--text-secondary); font-size: var(--text-sm); }
  [role='alert'] { color: var(--status-down); }
</style>
