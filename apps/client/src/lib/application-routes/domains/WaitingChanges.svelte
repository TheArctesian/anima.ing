<script lang="ts">
  import FormButton from '$lib/forms/FormButton.svelte';
  import { Clock } from '$lib/hosting/toolbar/clock.svelte';
  import { changeLine, changeTitle, minutesLeft } from './dialogs/draft';
  import type { DomainsStore } from './store.svelte';

  /** The DNS changes that wait for a person. Nothing is written before the review of each one. */
  const { dns, now }: { dns: DomainsStore; now: () => Date } = $props();
  const clock = new Clock(() => now().getTime());
  const waiting = $derived(dns.changes.flatMap((change) => {
    const minutes = change.state === 'WAITING' ? minutesLeft(change, clock.now) : null;
    return minutes === null ? [] : [{ change, minutes }];
  }));

  $effect(() => {
    const timer = setInterval(() => { clock.tick(); }, 15_000);
    return () => { clearInterval(timer); };
  });
</script>

{#if waiting.length > 0}
  <ul aria-label="DNS changes that wait for you">
    {#each waiting as { change, minutes } (change.id)}
      <li>
        <div>
          <b>{changeTitle(change, dns.preparedHere(change.id))}</b>
          <p>{changeLine(change)}. You have {minutes} {minutes === 1 ? 'minute' : 'minutes'} to decide.</p>
        </div>
        <FormButton tone="primary" onclick={() => { dns.dialog = { kind: 'review', change }; }}>Review</FormButton>
      </li>
    {/each}
  </ul>
{/if}

<style>
  ul {
    display: grid;
    gap: var(--border-thin);
    max-block-size: calc(var(--space-16) * 4);
    margin: 0;
    padding: 0;
    overflow-y: auto;
    border-radius: var(--radius-control);
    list-style: none;
  }

  li {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-4);
    padding: var(--space-3) var(--space-4);
    background: var(--accent-tint);
  }

  li > :global(button) { flex: none; }
  div { min-inline-size: 0; overflow-wrap: anywhere; }
  b { font-weight: var(--weight-medium); }
  p { margin: 0; color: var(--text-secondary); font-size: var(--text-sm); }
</style>
