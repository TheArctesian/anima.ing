<script lang="ts">
  import Icon from '$lib/icons/Icon.svelte';
  import PaymentCardRow from '$lib/hosted/card/PaymentCardRow.svelte';
  import AppleSoloRows from '$lib/hosted/apple/AppleSoloRows.svelte';
  import type { AppleStore } from '$lib/desktop/cloud/shell';
  import SettingRow from '$lib/settings/SettingRow.svelte';
  import { amountText } from './money';
  import { monthlyRows } from './monthly';
  import {
    ACCOUNT_PAGE,
    ESTIMATE_NOTE,
    FURTHER_HUB,
    NOT_AVAILABLE,
    OWES,
    SIGNED_OUT,
    THROUGH_APPLE,
    billingText,
    figuresTime,
    hoursText,
    priceText,
    type AccountUsage,
    type UsageAnswer,
  } from './usage';

  interface Props {
    /** Asks the account for its figures (`read.ts`); the hub holds none of them (HMD-073 in form B, HM-T68). */
    read: () => Promise<UsageAnswer>;
    now: () => Date;
    /** In the iPhone and iPad app: the purchase through Apple, in the place of the link to the account page (M5-10). */
    store?: AppleStore | null;
  }

  const { read, now, store = null }: Props = $props();
  let answer = $state<UsageAnswer | null>(null);
  let reads = $state(0);

  $effect(() => {
    void reads;
    let current = true;
    void read().then((value) => {
      if (current) answer = value;
    });
    return () => {
      current = false;
    };
  });

  const price = (usage: AccountUsage): string => (usage.further ? FURTHER_HUB : usage.throughApple ? THROUGH_APPLE : usage.price === null ? NOT_AVAILABLE : priceText(usage.price));
  const soFar = (usage: AccountUsage): string => (usage.amount === null ? NOT_AVAILABLE : amountText(usage.amount));
  const sentences = (...parts: readonly (string | false)[]): string => parts.filter((part) => part !== false).join(' ');
  const useText = (usage: AccountUsage): string =>
    sentences(`${hoursText(usage.awakeSeconds)} awake, ${hoursText(usage.asleepSeconds)} asleep.`, usage.amount !== null && ESTIMATE_NOTE);
</script>

<!-- The same facts as `anima billing` and the MCP tool, from the one answer of the account (contracts/account-usage.md). -->
{#if answer === null}
  <SettingRow label="Plan"><span class="value quiet">Loading…</span></SettingRow>
{:else if answer.state === 'figures'}
  {@const usage = answer.usage}
  <SettingRow label="Plan">
    {#snippet hint()}{#if usage.plan.charged}<p class="hint">{price(usage)}</p>{/if}{/snippet}
    <span class="value">{usage.plan.name}</span>
  </SettingRow>
  <SettingRow label="This month so far">
    {#snippet hint()}
      <p class="hint">{useText(usage)}</p>
    {/snippet}
    {#if usage.plan.charged}<span class="value">{soFar(usage)}</span>{/if}
  </SettingRow>
  {#if usage.monthly !== null}
    {#each monthlyRows(usage.monthly, store !== null) as row (row.label)}
      <SettingRow label={row.label}>
        {#snippet hint()}{#if row.hint !== null}<p class="hint">{row.hint}</p>{/if}{/snippet}
        <span class="value">{row.value}</span>
      </SettingRow>
    {/each}
  {/if}
  <SettingRow label="Billing">
    {#snippet hint()}<p class="hint">{sentences(billingText(usage), usage.owes && OWES)}</p>{/snippet}
    {#if store === null}
      <!-- eslint-disable-next-line svelte/no-navigation-without-resolve -- the account page on cloud.anima.ing, not a route of this app -->
      <a class="row-link" href={ACCOUNT_PAGE} target="_blank" rel="noopener noreferrer">Open account<Icon name="carbon:arrow-right" size="sm" /></a>
    {/if}
  </SettingRow>
  <!-- Not in the iPhone and iPad app (App Store rules), and not where another pays. -->
  {#if usage.card !== null && store === null && !usage.throughApple && !usage.paidByAnother}
    <PaymentCardRow card={usage.card} {now} onreturn={() => (reads += 1)} />
  {/if}
  {#if store !== null}<AppleSoloRows {store} onchange={() => (reads += 1)} />{/if}
  <p class="time">{figuresTime(usage.at, now())}</p>
{:else}
  <SettingRow label="Plan">
    {#snippet hint()}<p class="hint">{answer?.state === 'signed-out' ? SIGNED_OUT : NOT_AVAILABLE}</p>{/snippet}
    <span class="value quiet">—</span>
  </SettingRow>
{/if}

<style>
  .value {
    color: var(--text);
    font-size: var(--text-sm);
    font-variant-numeric: tabular-nums;
  }

  .quiet {
    color: var(--text-tertiary);
  }

  .time {
    margin: var(--space-2) var(--space-1) 0;
    color: var(--text-tertiary);
    font-size: var(--text-sm);
  }

  /* As the links of the Account section of the page. */
  .row-link {
    display: inline-flex;
    gap: var(--space-2);
    align-items: center;
    block-size: var(--space-8);
    padding: 0 var(--space-3);
    border-radius: var(--radius-md);
    color: var(--accent);
    font-size: var(--text-md);
    text-decoration: none;
    white-space: nowrap;
  }

  .row-link:hover {
    background: var(--surface-hover);
  }

  .row-link:focus-visible {
    outline: var(--border-focus) solid var(--focus-ring);
    outline-offset: var(--border-focus);
  }
</style>
