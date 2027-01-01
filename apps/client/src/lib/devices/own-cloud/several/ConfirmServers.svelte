<script lang="ts">
  import FormButton from '$lib/forms/FormButton.svelte';
  import Icon from '$lib/icons/Icon.svelte';
  import type { HubError } from '$lib/hub/hub';
  import AccountLimits from '../accounts/AccountLimits.svelte';
  import type { Account, CloudApi, Plan } from '../api';

  interface Props {
    api: Pick<CloudApi, 'limit'>;
    account: Account;
    plan: Plan;
    busy: boolean;
    problem: HubError | null;
    onconfirm: () => void;
    /** A limit was set, so the plan must be made again. */
    onlimited: () => void;
    onback: () => void;
  }

  const { api, account, plan, busy, problem, onconfirm, onlimited, onback }: Props = $props();
  let limiting = $state(false);
  const count = $derived(plan.names.length);
  const own = $derived(account.provider.sizedByHand);
  const amount = (value: number) => `${plan.account.currency} ${value.toFixed(2)}`;
  const total = $derived(own || plan.monthly == null ? null : amount(plan.monthly));
</script>

<div class="confirm">
  <h3>{count} servers in {account.label}</h3>
  <ul aria-label="Names of the servers">
    {#each plan.names as name (name)}<li><span class="named"><Icon name="carbon:bare-metal-server" size="sm" />{name}</span>{#if !own && plan.monthlyEach != null}<span>{amount(plan.monthlyEach)}</span>{/if}</li>{/each}
    {#if total !== null}<li class="total"><span>Total for a month</span><span>{total}</span></li>{/if}
  </ul>
  {#if own}
    <p>They run on your own hardware.</p>
  {:else}
    <p>{total === null ? `${account.provider.name} does not say the price here. Look at its price list first.` : 'Before tax.'} {account.provider.name} bills you until each server is deleted.</p>
  {/if}
  {#if plan.refusal != null}
    <p role="alert">{plan.refusal}</p>
  {:else if limiting}
    <AccountLimits {account} {api} ondone={() => { limiting = false; onlimited(); }} oncancel={() => { limiting = false; }} />
  {:else if total !== null && plan.account.monthlyLimit == null}
    <div class="limit">
      <p>This account has no monthly limit. With a limit, no person or agent can order more than you want to pay.</p>
      <FormButton icon="carbon:dashboard" size="sm" onclick={() => { limiting = true; }}>Set a limit</FormButton>
    </div>
  {/if}
  {#if problem !== null}<p role="alert">{problem.message}</p>{/if}
  {#if !limiting}
    <div class="actions">
      <FormButton icon="carbon:arrow-left" label="Back" aria-disabled={busy} onclick={onback} />
      {#if plan.refusal == null}
        <FormButton icon="carbon:add" tone="primary" {busy} onclick={onconfirm}>{total === null ? `Make ${String(count)} servers` : `Make ${String(count)} servers for ${total} a month`}</FormButton>
      {/if}
    </div>
  {/if}
</div>

<style>
  .confirm,
  .limit {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    justify-items: start;
    gap: var(--space-3);
  }

  ul {
    justify-self: stretch;
    margin: 0;
    padding: 0;
    list-style: none;
  }

  li {
    display: flex;
    flex-wrap: wrap;
    justify-content: space-between;
    gap: var(--space-2);
    padding-block: var(--space-1);
    font-size: var(--text-sm);
    font-variant-numeric: tabular-nums;
    overflow-wrap: anywhere;
  }

  .named {
    display: flex;
    align-items: center;
    gap: var(--space-2);
  }

  .total {
    border-block-start: var(--border-thin) solid var(--border-subtle);
    font-weight: var(--weight-medium);
  }

  h3,
  p {
    margin: 0;
    font-size: var(--text-sm);
  }

  p {
    color: var(--text-secondary);
  }

  .actions {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2);
  }

  [role='alert'] {
    color: var(--status-down);
  }
</style>
