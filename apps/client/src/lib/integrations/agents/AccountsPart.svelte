<script lang="ts">
  import type { AgentThreadLaunchProgram } from '$lib/code/bots/api';
  import type { BotsState } from '$lib/code/bots/bots.svelte';
  import type { LinkOpening } from '$lib/sources/connect/browser';
  import AccountConnect from './AccountConnect.svelte';
  import AccountRow from './AccountRow.svelte';
  import type { AgentAccounts } from './accounts.svelte';

  interface Props {
    accounts: AgentAccounts;
    bots: BotsState;
    program: AgentThreadLaunchProgram;
    now?: (() => Date) | undefined;
    opener?: (() => LinkOpening) | undefined;
  }

  const { accounts, bots, program, now = () => new Date(), opener }: Props = $props();
  const held = $derived(accounts.of(program));
</script>

<!-- The accounts of one agent program on the hub (THR-341 to THR-348, IT-10). -->
{#if accounts.list === null}
  <p role="status">{accounts.problem ?? 'Reading the accounts of the hub…'}</p>
{:else if held.length === 0}
  {#key program}<AccountConnect {accounts} {bots} {program} {opener} />{/key}
{:else}
  <div class="title">
    <h4>{held.length === 1 ? 'Account' : 'Accounts'}</h4>
    {#if accounts.can('test', program)}<p>Test uses a little of the account.</p>{/if}
  </div>
  {#if !held.some((account) => account.isDefault)}
    <p role="status">No account is the default, so a bot with no account of its own cannot run. Open the menu of an account and choose "Make default".</p>
  {/if}
  <ul>
    {#each held as account (account.id)}
      <AccountRow {accounts} {account} others={held.filter((each) => each.id !== account.id)} {bots} {program} now={now()} {opener} />
    {/each}
  </ul>
{/if}

<style>
  .title {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    justify-content: space-between;
    gap: var(--space-1) var(--space-3);
  }

  h4 {
    margin: 0;
    font-size: var(--text-sm);
    font-weight: var(--weight-medium);
  }

  ul {
    display: grid;
    gap: var(--space-2);
    margin: 0;
    padding: 0;
    list-style: none;
  }

  p {
    margin: 0;
    color: var(--text-secondary);
    font-size: var(--text-sm);
  }
</style>
