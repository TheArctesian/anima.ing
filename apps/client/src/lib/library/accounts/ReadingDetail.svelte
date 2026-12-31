<script lang="ts">
  import { resolve } from '$app/paths';
  import ConnectReading from './ConnectReading.svelte';
  import type { ReadingAccounts } from './reading.svelte';
  import ReadingRow from './ReadingRow.svelte';
  import { routesOf } from './providers';

  interface Props {
    reading: ReadingAccounts;
    service: string;
    /** False while the page that holds it is out of sight: it then asks the hub nothing by itself. */
    active?: boolean;
    /** False when a button elsewhere connects one more account. */
    adding?: boolean;
    pollMs?: number;
  }

  const { reading, service, active = true, adding = true, pollMs = 10_000 }: Props = $props();
  const accounts = $derived(reading.list?.filter((account) => account.provider === service) ?? []);

  // The hub and the companion change an account by themselves.
  $effect(() => {
    if (!active || accounts.length === 0) return undefined;
    const timer = setInterval(() => { if (!document.hidden && !reading.busy) void reading.load(); }, pollMs);
    return () => { clearInterval(timer); };
  });
</script>

<!-- The accounts of one book or film service, and the form that connects one (ITG-014). -->
{#if reading.list === null}
  <p role="status">{reading.problem ?? 'Reading your accounts…'}</p>
{:else}
  {#if accounts.length > 0}
    <ul>{#each accounts as account (account.id)}<ReadingRow {reading} {account} />{/each}</ul>
    <a href={resolve('/library')}>Review what it found in Library</a>
  {/if}
  {#if routesOf(service).length > 0 && (adding || accounts.length === 0)}
    {#if accounts.length > 0}<h4>Connect another account</h4>{/if}
    <ConnectReading {reading} {service} />
  {/if}
{/if}

<style>
  ul {
    display: grid;
    gap: var(--space-4);
    margin: 0;
    padding: 0;
    list-style: none;
  }

  h4,
  p {
    margin: 0;
    font-size: var(--text-sm);
  }

  h4 {
    font-weight: var(--weight-medium);
  }

  p {
    color: var(--text-secondary);
  }

  a {
    justify-self: start;
    color: var(--accent);
    font-size: var(--text-sm);
    text-underline-offset: var(--space-1);
  }
</style>
