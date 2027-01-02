<script lang="ts">
  import { untrack } from 'svelte';
  import Stepper from '$lib/forms/stepper/Stepper.svelte';
  import Icon from '$lib/icons/Icon.svelte';
  import type { HubError, HubResult } from '$lib/hub/hub';
  import type { Account, CloudApi, Options, Plan } from './api';
  import { KEEP, type Ending } from './ending';
  import { imagesIn, MOST_AT_ONCE, nameProblem, sizesIn } from './offer';
  import AccountChoice from './order/AccountChoice.svelte';
  import Extras from './order/Extras.svelte';
  import HandSize from './order/HandSize.svelte';
  import OrderBar from './order/OrderBar.svelte';
  import PlaceChoice from './order/PlaceChoice.svelte';
  import ServerCard from './order/ServerCard.svelte';
  import SizeChoice from './order/SizeChoice.svelte';
  import SystemChoice from './order/SystemChoice.svelte';
  import { markOf, shortName } from './order/system';
  import ConfirmServers from './several/ConfirmServers.svelte';
  import OrderProgress from './several/OrderProgress.svelte';
  import { BASE, firstImages, firstPlace, firstSize } from './suggested/first';
  import { keepChoice, lastAccount, lastChoice, START } from './suggested/last';
  import { here } from './suggested/near';

  interface Props {
    api: Pick<CloudApi, 'options' | 'create' | 'plan' | 'createSeveral' | 'ordered' | 'retry' | 'limit'>;
    accounts: readonly Account[];
    /** The account that is chosen first, for example the one that was connected just now. */
    first?: string | undefined;
    /** A limit of an account changed. */
    onlimited: () => void;
    pollMs: number;
    ondone: () => void;
    oncancel: () => void;
  }

  const { api, accounts, first, onlimited, pollMs, ondone, oncancel }: Props = $props();
  let chosenAccount = $state(untrack(() => first ?? lastAccount() ?? ''));
  let options = $state.raw<Options | null>(null);
  /** What the person typed; null while the name is the suggested one. */
  let typed = $state<string | null>(null);
  /** A name that is free on the link and at the provider. */
  let free = $state(BASE);
  let chosenPlace = $state('');
  let chosenSize = $state('');
  let chosenImage = $state('');
  let sshKey = $state('');
  let ending = $state.raw<Ending>(KEEP);
  let hand = $state({ ...START.hand });
  let wrongName = $state<string | null>(null);
  let problem = $state<HubError | null>(null);
  let busy = $state(false);
  let counted = $state('1');
  let wrongCount = $state<string | null>(null);
  /** What the hub says that several servers are called and cost; the person confirms it (CVM-034). */
  let plan = $state.raw<Plan | null>(null);
  let ordered = $state<string | null>(null);

  const account = $derived(accounts.find((one) => one.id === chosenAccount) ?? accounts[0]);
  const byHand = $derived(account?.provider.sizedByHand ?? false);
  const place = $derived(options?.locations.find((one) => one.id === chosenPlace)?.id ?? (options === null ? '' : firstPlace(options, byHand, here())));
  const sizes = $derived(options === null ? [] : sizesIn(options, place));
  const size = $derived(sizes.find((one) => one.id === chosenSize) ?? firstSize(sizes));
  const images = $derived(options === null ? [] : imagesIn(options, place));
  const image = $derived(images.find((one) => one.id === chosenImage) ?? firstImages(images)[0]);
  const fixed = $derived(options?.locations.length === 1 && images.length === 1 && image !== undefined
    ? { location: options.locations[0], system: image }
    : undefined);
  const count = $derived(/^\d+$/.test(counted.trim()) ? Number(counted) : 0);
  const many = $derived(count > 1);
  const name = $derived(typed ?? (many ? BASE : free));
  const ready = $derived(place !== '' && image !== undefined && (byHand || size !== undefined) && name.trim() !== '');

  async function load(id: string): Promise<void> {
    options = null;
    problem = null;
    const answer = await api.options(id);
    if (id !== account?.id) return;
    if (!answer.ok) {
      problem = answer.error;
      return;
    }
    const last = lastChoice(id);
    [chosenPlace, chosenSize, chosenImage, hand] = [last.place, last.size, last.image, { ...last.hand }];
    sshKey = answer.value.sshKeys.some((key) => key.id === last.sshKey) ? last.sshKey : '';
    options = answer.value;
    await findName(id);
  }

  /** Asks the hub for a free name. Without an answer the suggested name stays, and the hub checks it at the order. */
  async function findName(id: string): Promise<void> {
    if (place === '' || (!byHand && size === undefined)) return;
    const answer = await api.plan({ account: id, name: BASE, count: 1, location: place, ...kind });
    if (answer.ok && id === account?.id) free = answer.value.names[0] ?? BASE;
  }

  const kind = $derived(byHand ? { size: { ...hand } } : { type: size?.id ?? null });

  /** Asks the hub and keeps its refusal. */
  async function asked<T>(answer: Promise<HubResult<T>>): Promise<T | null> {
    busy = true;
    problem = null;
    const result = await answer;
    busy = false;
    if (result.ok) return result.value;
    problem = result.error;
    return null;
  }

  async function makePlan(): Promise<void> {
    if (account === undefined) return;
    plan = await asked(api.plan({ account: account.id, name: name.trim(), count, location: place, ...kind }));
  }

  async function order(event: SubmitEvent): Promise<void> {
    event.preventDefault();
    if (busy || !ready || account === undefined || image === undefined) return;
    wrongName = nameProblem(name.trim());
    wrongCount = count >= 1 && count <= MOST_AT_ONCE ? null : `Give a number from 1 to ${String(MOST_AT_ONCE)}.`;
    if (wrongName !== null || wrongCount !== null) return;
    if (many) {
      await makePlan();
      return;
    }
    const made = await asked(api.create({ account: account.id, name: name.trim(), image: image.id, ...rest(), ...kind }));
    if (made === null) return;
    remember();
    ondone();
  }

  /** The end is not kept: a server must never get a delete that the person did not choose for it. */
  function remember(): void {
    if (account !== undefined) keepChoice(account.id, { place, size: size?.id ?? '', image: image?.id ?? '', sshKey, hand: { ...hand } });
  }

  const rest = () => ({ location: place, sshKeys: sshKey === '' ? [] : [sshKey], end: ending.input });

  /** The plan has the ID of the order, so a second press after no answer makes nothing more. */
  async function confirm(): Promise<void> {
    if (busy || plan === null || account === undefined || image === undefined) return;
    ordered = await asked(api.createSeveral({ account: account.id, order: plan.order, names: [...plan.names], monthly: plan.monthly ?? null, image: image.id, ...rest(), ...kind }));
    if (ordered !== null) remember();
  }

  const accountId = $derived(account?.id);
  $effect(() => { if (accountId !== undefined) void load(accountId); });
</script>

{#if ordered !== null}
  <OrderProgress {api} order={ordered} {ondone} {pollMs} />
{:else if plan !== null && account !== undefined}
  <ConfirmServers {api} {account} {plan} {busy} {problem} onconfirm={() => void confirm()} onlimited={() => { onlimited(); void makePlan(); }} onback={() => { plan = null; problem = null; }} />
{:else}
<form onsubmit={order} novalidate>
  <AccountChoice {accounts} chosen={accountId} onchoose={(id) => { chosenAccount = id; }} />
  {#if options !== null}
    <ServerCard {name} problem={wrongName ?? undefined} mark={image?.name ?? ''} {many} onname={(value) => { typed = value; }}>
      {#snippet amount()}<Stepper bind:value={counted} label="How many" min={1} max={MOST_AT_ONCE} invalid={wrongCount !== null} oncommit={() => { wrongCount = null; }} />{/snippet}
    </ServerCard>
    {#if wrongCount !== null}<p role="alert">{wrongCount}</p>{/if}
    {#if fixed?.location}
      <dl class="included">
        <div>
          <dt><Icon name="carbon:location" size="sm" />Location</dt>
          <dd>{fixed.location.name}</dd>
        </div>
        <div>
          <dt><Icon name={markOf(fixed.system.name)} size="sm" />System</dt>
          <dd>{shortName(fixed.system.name)}</dd>
        </div>
      </dl>
    {:else}
      <PlaceChoice label="Location" places={options.locations} chosen={place} onchoose={(id) => { chosenPlace = id; }} />
    {/if}
    {#if byHand}
      <HandSize bind:hand />
    {:else if size === undefined}
      <p>Nothing is for sale in this location now.</p>
    {:else}
      <SizeChoice {sizes} chosen={size} currency={options.currency} onchoose={(id) => { chosenSize = id; }} />
    {/if}
    {#if !fixed?.location}
      <SystemChoice {images} chosen={image} onchoose={(id) => { chosenImage = id; }} />
    {/if}
    <Extras bind:ending bind:sshKey sshKeys={options.sshKeys} />
  {:else if problem === null}
    <p role="status">Loading server options…</p>
  {/if}
  {#if problem !== null}<p role="alert">{problem.message}</p>{/if}
  <OrderBar size={byHand ? undefined : size} {byHand} currency={options?.currency ?? ''} provider={account?.provider.name ?? 'The provider'} count={Math.max(count, 1)} {busy} {ready} {oncancel} />
</form>
{/if}

<style>
  form {
    container-type: inline-size;
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: var(--space-4);
  }

  .included {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    margin: 0;
    padding-block: var(--space-3);
    background: var(--surface-sunken);
    border-radius: var(--radius-panel);
    font-size: var(--text-sm);
    overflow-wrap: anywhere;
  }

  .included div {
    padding-inline: var(--space-3);
  }

  .included div + div {
    border-inline-start: var(--border-thin) solid var(--border-subtle);
  }

  dt {
    display: flex;
    align-items: center;
    gap: var(--space-1);
    color: var(--text-secondary);
    font-size: var(--text-xs);
  }

  dd {
    margin: var(--space-1) 0 0;
    font-weight: var(--weight-medium);
    line-height: var(--leading-tight);
  }

  p {
    margin: 0;
    color: var(--text-secondary);
    font-size: var(--text-sm);
  }

  [role='alert'] {
    color: var(--status-down);
  }
</style>
