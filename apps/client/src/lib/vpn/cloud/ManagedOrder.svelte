<script lang="ts">
  import { onMount } from 'svelte';
  import FormButton from '$lib/forms/FormButton.svelte';
  import { vpnOperation, type ManagedReceipt, type VpnOffer, type VpnReview } from '$lib/desktop/link/exit';
  import type { LinkDevice } from '$lib/link/api';
  import { read, write } from '../runtime/preferences';

  let { origin, nodes, connect, active, locked, review, offer }: {
    origin: string; nodes: readonly LinkDevice[]; connect: (key: string) => Promise<void>;
    active: string; locked: boolean; review?: VpnReview | undefined; offer?: VpnOffer | undefined;
  } = $props();
  const labels: Record<string, string> = {
    requested: 'Waiting for the Cloud worker', dispatch_pending: 'Confirming server creation',
    enrolling: 'Joining your Hub', enrolled: 'Checking the VPN connection', ready: 'Server ready',
    status_unknown: 'Waiting for a fresh status', terminating: 'Removing server',
    revocation_unconfirmed: 'Checking access removal', retired: 'Server removed', refused: 'Request declined',
  };
  const slot = '.managed-request';
  let id = $state('');
  let receipt = $state<ManagedReceipt>();
  let reviewing = $state('');
  let stopping = $state(false);
  let busy = $state(false);
  let error = $state('');
  let now = $state(0);
  let closed = false;
  let target = $derived(receipt?.state === 'ready' && receipt.remove_at > now &&
    nodes.find(n => n.key === receipt?.target_key));
  let done = $derived(receipt?.state === 'retired' || receipt?.state === 'refused');

  function start(): void {
    const selection = review?.selection;
    if (closed || busy || locked || id || !selection || !offer || !review) return;
    if (selection.request !== reviewing || selection.offer !== offer.id ||
        offer.stock !== 'available' || offer.model !== 'managed' || review.expires_at <= Date.now()/1000) return;
    write(origin, slot, selection.request);
    if (read(origin, slot) !== selection.request) {
      error = 'Enable local storage to recover this order before starting.';
      return;
    }
    id = selection.request;
    void run('provision');
  }

  async function joinVerified(next: ManagedReceipt, expected: string): Promise<void> {
    if (expected && !locked && next.state === 'ready' && next.target_key === expected &&
        next.remove_at > Date.now()/1000 && nodes.some(n => n.key === expected)) await connect(expected);
  }

  async function run(action: 'status' | 'terminate' | 'provision', join = false): Promise<void> {
    if (closed || busy) return;
    const selection = review?.selection;

    const expected = join && target ? target.key : '';
    busy = true;
    stopping = false;
    error = '';
    try {
      const next = await vpnOperation(action === 'provision' && selection
        ? { action, request: id, offer: selection.offer, revision: selection.revision }
        : { action: action === 'terminate' ? 'terminate' : 'status', request: id });
      if (closed) return;
      if (next.version !== 1 || next.request !== id || !Object.hasOwn(labels, next.state)) throw new Error();
      receipt = next;
      await joinVerified(next, expected);
    } catch {
      receipt = undefined;
      error = 'Could not confirm this request. Refresh to recover it. No second order will be sent.';
    } finally { busy = false; }
  }
  onMount(() => {
    now = Date.now()/1000;
    id = read(origin, slot);
    if (id) void run('status');
    const timer = setInterval(() => {
      now = Date.now()/1000;
      if (id && !done && !stopping && !error) void run('status');
    }, 4000);
    return () => { closed = true; clearInterval(timer); };
  });
</script>

{#if id || (offer && review && review.expires_at > now)}
  <article>
    {#if id}
      <strong role="status">{receipt ? labels[receipt.state] : 'Checking your order'}</strong>
      {#if receipt && /^[a-f0-9]{32}$/.test(id)}
        <details>
          <summary>Follow in the CLI</summary>
          <p>Use the same Anima account on this computer.</p>
          <code>anima cloud status {id}</code>
        </details>
      {/if}
      {#if done}
        <FormButton size="sm" onclick={() => { write(origin, slot, ''); id = ''; receipt = undefined; reviewing = ''; }}>Done</FormButton>
      {:else}
        {#if receipt}
          <p>Automatic removal scheduled for {new Date(receipt.remove_at * 1000).toLocaleTimeString()}.</p>
          {#if target && target.key !== active}
            <FormButton tone="primary" disabled={locked || busy} onclick={() => void run('status', true)}>Connect to server</FormButton>
          {:else if receipt.state === 'ready' && !target}
            <p>Waiting for this server’s verified key on your current Hub.</p>
          {/if}
        {/if}
        {#if error}
          <FormButton size="sm" disabled={busy} onclick={() => void run('status')}>Refresh order</FormButton>
        {:else if stopping}
          <p>Removing this server ends its VPN sessions.</p>
          <FormButton size="sm" onclick={() => { stopping = false; }}>Keep server</FormButton>
          <FormButton size="sm" disabled={busy || !!active} onclick={() => void run('terminate')}>Confirm removal</FormButton>
        {:else if receipt && receipt.state !== 'terminating'}
          <FormButton size="sm" disabled={busy || !!active} onclick={() => { stopping = true; }}>Remove server</FormButton>
          {#if active}<p>Disconnect before removing a server.</p>{/if}
        {/if}
      {/if}
    {:else if review && offer}
      {#if reviewing === review.selection.request}
        <strong>Review VPN server · {offer.region.toUpperCase()}</strong>
        <p>{offer.cpu} CPU · {offer.memory_mib} MiB RAM · {offer.disk_gib} GiB disk</p>
        <p>Maximum USD ${(review.maximum_usd_cents / 100).toFixed(2)} · Automatically removed at {new Date(review.remove_at * 1000).toLocaleTimeString()}.</p>
        <p>Start the server now. Choose Connect when it joins your Hub.</p>
        <FormButton size="sm" onclick={() => { reviewing = ''; }}>Cancel</FormButton>
        <FormButton tone="primary" disabled={locked || busy} onclick={start}>Start VPN server</FormButton>
      {:else}
        <FormButton tone="primary" disabled={locked} onclick={() => { reviewing = review?.selection.request ?? ''; }}>Review server</FormButton>
      {/if}
    {/if}
    {#if error}<p role="alert">{error}</p>{/if}
  </article>
{/if}

<style>
  article { flex-basis: 100%; display: flex; flex-wrap: wrap; gap: var(--space-2); align-items: center; }
  details { flex-basis: 100%; min-width: 0; }
  summary { cursor: pointer; }
  code { overflow-wrap: anywhere; user-select: all; }
  p, strong { flex-basis: 100%; margin: 0; }
</style>
