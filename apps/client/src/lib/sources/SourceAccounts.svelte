<script lang="ts">
  import AccountRow from './accounts/AccountRow.svelte';
  import DisconnectDialog from './accounts/DisconnectDialog.svelte';
  import type { Source } from './api';
  import type { LinkOpening } from './connect/browser';
  import ConnectSource from './ConnectSource.svelte';
  import type { AccountRow as Account, SourcesStore } from './store.svelte';

  interface Props {
    /** The owner reads it and stops it. */
    store: SourcesStore;
    source: Pick<Source, 'key' | 'name'>;
    /** False when a button elsewhere connects one more account. */
    adding?: boolean;
    now?: () => Date;
    opener?: () => LinkOpening;
  }

  const { store, source, adding = true, now = () => new Date(), opener }: Props = $props();
  let disconnecting = $state<Account | null>(null);
  const accounts = $derived(store.rows.filter((account) => account.sourceKey === source.key));

  /** An account with a refused key needs the same form again. */
  const refused = $derived(accounts.some((account) => account.health === 'NEEDS_RECONNECT'));
  const shows = $derived(adding || refused || accounts.length === 0);

  function disconnect(deleteRecords: boolean): void {
    const account = disconnecting;
    disconnecting = null;
    if (account !== null) void store.remove(account.id, deleteRecords);
  }
</script>

<!-- The accounts of one source, and the way to connect one more (SRC-003, ITG-003). -->
{#if accounts.length > 0}
  <ul class="accounts">
    {#each accounts as account (account.id)}
      <li>
        <AccountRow
          {account}
          now={now()}
          refusal={store.refusals[account.id] ?? ''}
          working={store.working[account.id] === true}
          onSync={() => void store.sync(account.id)}
          onPause={(paused) => void store.setPaused(account.id, paused)}
          onDisconnect={() => {
            disconnecting = account;
          }}
        />
      </li>
    {/each}
  </ul>
{/if}

<div class="connect">
  {#if accounts.length > 0 && shows}<h3>{refused ? 'Connect again' : 'Add an account'}</h3>{/if}
  <ConnectSource {store} {source} {opener} quiet={!shows} />
</div>

{#if disconnecting !== null}
  <DisconnectDialog
    label={disconnecting.label}
    sourceName={disconnecting.sourceName}
    onConfirm={disconnect}
    onCancel={() => {
      disconnecting = null;
    }}
  />
{/if}

<style>
  .accounts {
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .accounts > li:first-child > :global(.row) {
    padding-block-start: 0;
    border-block-start: 0;
  }

  .connect {
    display: grid;
    gap: var(--space-3);
  }

  .accounts + .connect {
    padding-block-start: var(--space-4);
    border-block-start: var(--border-thin) solid var(--border-subtle);
  }

  .connect:not(:has(*)) {
    display: none;
  }

  h3 {
    margin: 0;
    font-size: var(--text-sm);
    font-weight: var(--weight-medium);
  }
</style>
