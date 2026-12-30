<script lang="ts">
  import { cloud, type ExitHost } from '$lib/desktop/link/exit';
  import Input from '$lib/forms/input/Input.svelte';
  import Select from '$lib/forms/input/Select.svelte';
  import FormButton from '$lib/forms/FormButton.svelte';
  import CopyText from '$lib/forms/copy/CopyText.svelte';

  import { useHub } from '$lib/hub/context';
  import { read, write } from '../runtime/preferences';
  import { exitKeyOf } from '../exit-key/exit-key.svelte';
  import { rentals, update, cost } from '../runtime/rentals';
  import { onMount } from 'svelte';
  import type { Location } from './locations';
  const origin = useHub().address.origin;
  const exitKey = exitKeyOf(origin);
  const saved = $derived(exitKey.saved);
  let plans = $state<{ id: string; monthly_cost: number }[]>([]);
  let history = $state(rentals(origin));
  let now = $state(Date.now());
  let cap = $state(read(origin, '.cap'));
  let expiry = $state('0');
  let remove = $state(false);
  const price = $derived(plans.find((p) => p.id === plan)?.monthly_cost ?? 0);
  const allowed = $derived(price > 0 && (!cap || Number(cap) >= price));
  onMount(() => {
    const timer = setInterval(() => { history = rentals(origin); now = Date.now(); }, 10000);
    return () => clearInterval(timer);
  });

  async function credential(): Promise<void> {
    busy = true;
    error = '';
    if (await (saved ? exitKey.forget() : exitKey.save(token))) token = '';
    else error = exitKey.problem;
    busy = false;
  }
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

  function reserve(label: string, pending: string, creating: boolean) {
    const start = Date.now();
    const row = {
      label, start, name, monthly: price,
      expiry: saved && Number(expiry) ? start + Number(expiry) * 3600000 : 0,
      onDisconnect: saved && remove,
    };
    if (creating && (row.expiry || row.onDisconnect)) {
      update(origin, pending, { id: pending, ...row });
      if (!rentals(origin).some((r) => r.id === pending)) throw 'Cannot store cleanup settings. No order placed.';
    }
    return row;
  }

  async function run(action: 'plans' | 'create' | 'status' | 'destroy'): Promise<void> {
    if (busy) return;
    busy = true;
    error = '';
    try {
      if (action === 'plans') {
        plan = '';
        plans = [];
        plans = await cloud<typeof plans>({ action: 'quotes', region });
        if (plans.length === 0) error = 'No supported plans available here.';
      } else {
        ordering = true;
        const label = `exit-${region}-${name}-${crypto.randomUUID().slice(0, 8)}`;
        const invite = action === 'create' ? await enroll(label) : '';
        const credentials: Record<string, string> = saved ? { vault: origin } : { token };
        const ceiling = String(Math.round(price * 100));
        const pending = 'pending:' + label;
        const row = reserve(label, pending, action === 'create');
        host = await cloud<ExitHost>({ action, ...credentials, name, region, plan, invite, confirm, ceiling, label: action === 'create' ? label : '' });
        if (action === 'create') {
          update(origin, pending);
          update(origin, host.id, { id: host.id, ...row });
          created(label);
        }
        if (action === 'destroy') { update(origin, host.id); created(''); }
        history = rentals(origin);
        token = '';
      }
    } catch (reason) {
      error = typeof reason === 'string' ? reason.replace(/vultr/gi, 'your provider') : 'Check this order with your provider before retrying.';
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
    {#if !selected}
      {#each history as item (item.id)}
        <FormButton tone="ghost" onclick={() => { name = item.name; host = undefined; confirm = ''; }}>
          {item.name} · ~${cost(item, now)} {item.failed ? '· cleanup failed' : ''}
        </FormButton>
        {#if item.id.startsWith('pending:')}
          <small>Unconfirmed purchase. Check your provider before dismissing this reminder.</small>
          <FormButton tone="ghost" onclick={() => { update(origin, item.id); history = rentals(origin); }}>Dismiss unconfirmed order</FormButton>
        {/if}
        {#if item.expiry}<small>Expires {new Date(item.expiry).toLocaleString()}</small>{/if}
        {#if item.onDisconnect}<small>Deletes on disconnect</small>{/if}
      {/each}
    {/if}
    <Input aria-label="Order name"  placeholder="Order name" bind:value={name} oninput={() => { host = undefined; confirm = ''; }} />
    {#if !saved}
      <Input aria-label="Provider API key"  type="password" autocomplete="off" placeholder="Provider API key" bind:value={token} />
      <small>Or save it once with your cloud account: Settings, Integrations.</small>
    {/if}
    <FormButton tone="ghost" aria-disabled={saved ? history.some((r) => r.onDisconnect || !!r.expiry) : !token}
      onclick={() => void credential()}>{saved ? 'Forget saved key' : 'Save key in system keychain'}</FormButton>
    {#if !selected}
      <FormButton tabindex={0} aria-disabled={(!saved && !token) || !name} onclick={() => void run('status')}>Check order</FormButton>
    {/if}
    {#if host}
      <p>{host.region} · {host.plan} · {host.status}</p>
      <CopyText label="Instance ID" text={host.id} />
      {#if host.status !== 'deletion requested'}
        <p>Charges continue until deletion. Confirm the ID to delete manually.</p>
        <Input aria-label="Confirm instance ID" placeholder="Instance ID to delete" bind:value={confirm} />
        <div><FormButton tabindex={0} tone="danger" aria-disabled={(!saved && !token) || confirm !== host.id} onclick={() => void run('destroy')}>Delete instance</FormButton></div>
      {/if}
    {:else if canRent && selected}
      {#if plans.length > 0}
        <Select aria-label="Compute plan" bind:value={plan} onchange={() => { confirm = ''; }}>
          <option value="" disabled>Compute plan</option>
          {#each plans as item (item.id)}<option value={item.id}>{item.id} · ${item.monthly_cost}/mo</option>{/each}
        </Select>
        {#if plan && selected}
          <p>${price}/month · ~${(price / 672).toFixed(4)}/hour before extras and taxes</p>
          <Input aria-label="Monthly plan limit" placeholder="Monthly limit per node in USD" value={cap}
            oninput={(e) => { cap = e.currentTarget.value; write(origin, '.cap', cap); confirm = ''; }} />
          {#if !allowed}<p role="alert">Plan exceeds your monthly limit.</p>{/if}
          {#if saved}
            <Select aria-label="Node lifetime" bind:value={expiry} onchange={() => { confirm = ''; }}>
              <option value="0">Keep until deleted</option>
              {#each [1, 6, 24, 168] as hours (hours)}<option value={String(hours)}>Delete after {hours} hours</option>{/each}
            </Select>
            <label><input type="checkbox" bind:checked={remove} onchange={() => { confirm = ''; }} /> Delete after disconnecting or switching</label>
            <p>Automatic deletion requires Anima running, signed in and online. A pause also disconnects. Charges continue if cleanup fails.</p>
          {:else}
            <small>Save the API key to enable automatic deletion.</small>
          {/if}
          <label><input type="checkbox" checked={confirm === 'accept-charges'} onchange={(event) => { confirm = event.currentTarget.checked ? 'accept-charges' : ''; }} />
            I accept my provider’s charges for one {plan} instance in {selected.city} until I delete it.
          </label>
          <div><FormButton tabindex={0} aria-disabled={!/^[a-z0-9-]{1,40}$/.test(name) || !allowed || (!saved && !token) || confirm !== 'accept-charges'} onclick={() => void run('create')}>Rent and connect</FormButton></div>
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
