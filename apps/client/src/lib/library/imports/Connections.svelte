<script lang="ts">
  import { onMount } from 'svelte';
  import { useHub } from '$lib/hub/context';
  import type { LibraryConnectionsQuery, LibraryConnectionInput } from '$lib/hub/generated/graphql';
  import { connections, connection, incoming } from './api';
  import type { Row } from './reader';
  type Account = LibraryConnectionsQuery['libraryConnections'][number];
  let { review }: { review: (source: Account, items: Row[]) => void } = $props();
  const hub = useHub();
  let accounts = $state<Account[]>([]);
  let provider = $state('Goodreads');
  let label = $state('');
  let value = $state('');
  let error = $state('');
  let busy = $state(false);
  let removing = $state('');
  let code = $state('');
  let pending = $state('');
  async function load() {
    const result = await hub.request(connections, {});
    if (!result.ok) {
      error = result.error.message;
      return;
    }
    accounts = result.value.libraryConnections;
    if (!accounts.some((a) => a.id === pending && ['waiting', 'syncing', 'retry'].includes(a.state))) code = '';
  }
  onMount(() => {
    void load();
    const timer = setInterval(() => {
      if (!document.hidden && !busy) void load();
    }, 10000);
    return () => clearInterval(timer);
  });
  async function manage(input: LibraryConnectionInput) {
    error = removing = '';
    busy = true;
    const result = await hub.request(connection, { input }, 25000);
    if (!result.ok) {
      error = result.error.message;
      busy = false;
      return;
    }
    if (input.action === 'connect') {
      pending = result.value.manageLibraryConnection.id;
      code = result.value.manageLibraryConnection.code ?? '';
      label = value = '';
    }
    await load();
    busy = false;
  }
  async function open(account: Account) {
    busy = true;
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
<p>
  Refresh runs on your hub every six hours while Library is enabled. A unique ISBN can update an existing copy. Review everything else.
</p>
{#each accounts as a (a.id)}
  <article>
    <strong>{a.provider} · {a.label}</strong> · {a.state}
    {#if a.checked}<p>Last refreshed {new Date(a.checked).toLocaleString()}</p>{/if}
    {#if a.state === 'expired'}<p>Authorization expired. Disconnect and link the account again.</p>{/if}
    {#if a.state === 'retry'}<p>Could not refresh. The hub will retry automatically.</p>{/if}
    {#if pending === a.id && code}
      <p>
        Open <a href="https://hardcover.app/link" target="_blank" rel="noreferrer">Hardcover</a> and enter <strong>{code}</strong> to approve
        reading access.
      </p>
    {/if}
    <div class="bar">
      {#if a.provider !== 'Letterboxd'}<button disabled={busy} onclick={() => open(a)}>Review unmatched</button>{:else}<p>
          Review diary entries under Films.
        </p>{/if}
      <button disabled={busy || !['ready', 'retry'].includes(a.state)} onclick={() => manage({ action: 'refresh', id: a.id })}>
        Refresh
      </button>
      {#if removing === a.id}
        <button disabled={busy} onclick={() => manage({ action: 'disconnect', id: a.id })}>
          Remove connection and keep saved records
        </button>
        <button onclick={() => (removing = '')}>Cancel</button>
      {:else}<button onclick={() => (removing = a.id)}>Disconnect</button>{/if}
    </div>
  </article>
{/each}
<fieldset disabled={busy}>
  <legend>Connect</legend>
  <label>
    Service<select bind:value={provider} onchange={() => (value = '')}>
      <option>Goodreads</option><option>Hardcover</option><option>Letterboxd</option>
    </select>
  </label>
  <label>Account name<input bind:value={label} maxlength="100" /></label>
  {#if provider === 'Hardcover'}
    <label>Public OAuth client ID<input bind:value autocomplete="off" /></label>
  {:else}
    <label>{provider} RSS feed URL<input type="password" bind:value autocomplete="off" /></label>
  {/if}
  <button
    class="primary"
    disabled={!value.trim() || !label.trim()}
    onclick={() => manage({ action: 'connect', provider, label, value: value.trim() })}
  >
    {provider === 'Hardcover' ? 'Sign in with Hardcover' : 'Connect feed'}
  </button>
</fieldset>
{#if error}<p role="status">{error}</p>{/if}
