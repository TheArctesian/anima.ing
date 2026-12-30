<script lang="ts">
  import { onMount } from 'svelte';
  import { resolve } from '$app/paths';
  import { useHub } from '$lib/hub/context';
  import { ReadingAccounts } from '../accounts/reading.svelte';
  import { meaningOf, type ReadingAccount } from '../accounts/providers';
  import { incoming } from './api';
  import type { Row } from './reader';

  interface Props {
    review: (source: ReadingAccount, items: Row[]) => void;
    /** The person goes to the accounts in Settings. */
    leave: () => void;
  }

  let { review, leave }: Props = $props();
  const hub = useHub();
  const reading = new ReadingAccounts(hub);
  let error = $state('');
  let busy = $state(false);

  onMount(() => {
    void reading.load();
    const timer = setInterval(() => {
      if (!document.hidden && !busy) void reading.load();
    }, 10000);
    return () => clearInterval(timer);
  });

  async function open(account: ReadingAccount) {
    busy = true;
    error = '';
    const result = await hub.request(incoming, { account: account.id });
    busy = false;
    if (!result.ok) {
      error = result.error.message;
      return;
    }
    if (!result.value.libraryIncoming.length) {
      error = 'No unmatched books to review.';
      return;
    }
    review(
      account,
      result.value.libraryIncoming.map((i) => ({
        title: i.title,
        author: i.author,
        externalId: i.externalId,
        isbn: i.isbn ?? '',
        status: i.status ?? undefined,
        finished: i.finished ?? undefined,
        rating: i.rating ?? undefined,
      })),
    );
  }
</script>

<h3>Reading accounts</h3>
<p>A unique ISBN can update an existing copy. Review everything else.</p>
{#each reading.list ?? [] as a (a.id)}
  <article>
    <strong>{a.provider} · {a.label}</strong>
    <p>{meaningOf(a).words}</p>
    {#if a.provider === 'Letterboxd'}<p>Review diary entries under Films.</p>{:else}<button disabled={busy} onclick={() => open(a)}>Review unmatched</button>{/if}
  </article>
{/each}
<p><a href={resolve('/settings?integration=reading-Hardcover#settings-integrations')} onclick={leave}>Connect or manage accounts in Settings</a></p>
{#if error || reading.problem}<p role="status">{error || reading.problem}</p>{/if}
