<script lang="ts">
  import AccountRow from './accounts/AccountRow.svelte';
  import DisconnectDialog from './accounts/DisconnectDialog.svelte';
  import type { Source } from './api';
  import type { LinkOpening } from './connect/browser';
  import ConnectDawarich from './dawarich/ConnectDawarich.svelte';
  import ConnectGithubDialog from './connect/ConnectGithubDialog.svelte';
  import GithubConnect from './connect/GithubConnect.svelte';
  import type { AccountRow as Account, SourcesStore } from './store.svelte';

  interface Props {
    /** The owner reads it and stops it. */
    store: SourcesStore;
    source: Pick<Source, 'key' | 'name'>;
    now?: () => Date;
    opener?: () => LinkOpening;
  }

  const { store, source, now = () => new Date(), opener }: Props = $props();
  let connecting = $state(false);
  let disconnecting = $state<Account | null>(null);
  const accounts = $derived(store.rows.filter((account) => account.sourceKey === source.key));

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
  {#if accounts.length > 0}<h3>Add an account</h3>{/if}
  {#if source.key === 'github'}
    <!-- The operator makes the GitHub App in their own account; Anima.ing only keeps its key (PRJ-018). -->
    <p>Makes a GitHub App in your account; the hub keeps its key.</p>
    <GithubConnect
      {opener}
      onKeyFile={() => {
        connecting = true;
      }}
    />
  {:else if source.key === 'dawarich'}
    <ConnectDawarich {accounts} onConnect={(input) => store.connectDawarich(input)} />
  {:else}
    <p>This version of the app cannot connect {source.name}. Update the app, or use <code>anima source connect</code>.</p>
  {/if}
</div>

{#if connecting}
  <ConnectGithubDialog
    onConnect={(input) => store.connect(input)}
    onClose={() => {
      connecting = false;
    }}
  />
{/if}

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

  h3,
  p {
    margin: 0;
    font-size: var(--text-sm);
  }

  h3 {
    font-weight: var(--weight-medium);
  }

  p {
    color: var(--text-secondary);
  }
</style>
