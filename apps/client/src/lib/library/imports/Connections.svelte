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
  let local = $state(false);
  const browser = $derived(provider !== 'Hardcover' && (local || !['Goodreads','Letterboxd'].includes(provider)));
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
    if (input.action === 'connect' || input.action === 'browser') {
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
  Feeds and Hardcover refresh on the hub every six hours. Local accounts need the companion running on your computer. A unique ISBN can update an existing copy. Review everything else.
</p>
{#each accounts as a (a.id)}
  <article>
    <strong>{a.provider} · {a.label}</strong> · {a.state.replace('local-', 'Local sync · ')}
    {#if a.state.startsWith('local-')}
      {@const command = 'node --experimental-strip-types apps/client/browser/library/companion.ts ' + a.id}
      <details open={['local-waiting','local-expired','local-retry'].includes(a.state) || removing === a.id}>
        <summary>{a.state === 'local-expired' ? 'Sign in again' : 'Local sync setup'}</summary>
        {#if removing === a.id}
          <p>Disconnect stops imports. Stop the companion and remove its local profile with</p>
          <code>{command} --forget</code>
        {:else}
          {#if a.state === 'local-retry'}<p>Refresh failed. Check the library page and restart the companion if needed.</p>{/if}
          <p>Run from the Anima checkout with a signed-in Anima CLI and Playwright Chromium. Sign in to {a.provider} in the new window.</p>
          <code>{command}{a.state === 'local-retry' ? ' --login' : ''}</code>
          {#if a.provider === 'Audible'}
            <p>Already using audible-cli? Add <code>--audible PROFILE</code> to the setup command in place of browser sign-in.
              Replace PROFILE with your local profile name. Disconnect leaves that separate CLI profile in place.</p>
          {/if}
          <p>Keep the companion running for six-hour refreshes. Your browser session stays on this computer.</p>
        {/if}
      </details>
    {/if}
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
      <button disabled={busy || !['ready', 'retry', 'local-ready', 'local-retry'].includes(a.state)} onclick={() => manage({ action: 'refresh', id: a.id })}>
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
    Service<select bind:value={provider} onchange={() => {value = ''; local = false;}}>
      {#each ['Audible','Goodreads','Hardcover','StoryGraph','Kindle','Letterboxd'] as name (name)}
        <option>{name}</option>
      {/each}
    </select>
  </label>
  <label>Account name<input bind:value={label} maxlength="100" /></label>
  {#if provider === 'Goodreads' || provider === 'Letterboxd'}
    <label>Connection<select bind:value={local}><option value={false}>RSS feed</option><option value={true}>Local browser</option></select></label>
  {/if}
  {#if browser}
    <p>Experimental · Requires the desktop companion and a local sign-in. Review the record count before sending to your hub.</p>
    {#if provider === 'Audible'}<p>Use Audible US in a dedicated browser or a named profile from the unofficial audible-cli.</p>{/if}
    {#if provider === 'Kindle'}<p>Imports books with annotations from Notebook. Use My Clippings for passages.</p>{/if}
    {#if provider === 'StoryGraph'}<p>Imports books from Books Read.</p>{/if}
  {:else if provider === 'Hardcover'}
    <label>Public OAuth client ID<input bind:value autocomplete="off" /></label>
  {:else}
    <label>{provider} RSS feed URL<input type="password" bind:value autocomplete="off" /></label>
  {/if}
  <button
    class="primary"
    disabled={(!browser && !value.trim()) || !label.trim()}
    onclick={() => manage(browser ? {action:'browser',provider,label} : { action: 'connect', provider, label, value: value.trim() })}
  >
    {browser ? 'Set up local sync' : provider === 'Hardcover' ? 'Sign in with Hardcover' : 'Connect feed'}
  </button>
</fieldset>
{#if error}<p role="status">{error}</p>{/if}
