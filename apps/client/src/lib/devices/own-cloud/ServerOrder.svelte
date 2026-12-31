<script lang="ts">
  import { untrack } from 'svelte';
  import FormButton from '$lib/forms/FormButton.svelte';
  import Field from '$lib/forms/field/Field.svelte';
  import Input from '$lib/forms/input/Input.svelte';
  import Select from '$lib/forms/input/Select.svelte';
  import type { HubError, HubResult } from '$lib/hub/hub';
  import type { Account, CloudApi, Options, Plan } from './api';
  import { KEEP, type Ending } from './ending';
  import EndingField from './EndingField.svelte';
  import { imagesIn, MOST_AT_ONCE, nameProblem, priceOf, sizesIn, totalOf } from './offer';
  import ConfirmServers from './several/ConfirmServers.svelte';
  import OrderProgress from './several/OrderProgress.svelte';
  import { BASE, firstImage, firstPlace, firstSize } from './suggested/first';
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
  let count = $state<number | null | undefined>(1);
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
  const image = $derived(images.find((one) => one.id === chosenImage) ?? firstImage(images));
  const many = $derived(typeof count === 'number' && count > 1);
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
    plan = await asked(api.plan({ account: account.id, name: name.trim(), count: count ?? 1, location: place, ...kind }));
  }

  async function order(event: SubmitEvent): Promise<void> {
    event.preventDefault();
    if (busy || !ready || account === undefined || image === undefined) return;
    wrongName = nameProblem(name.trim());
    wrongCount = Number.isInteger(count) && Number(count) >= 1 && Number(count) <= MOST_AT_ONCE ? null : `Give a number from 1 to ${String(MOST_AT_ONCE)}.`;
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

{#snippet amount(label: string, key: keyof typeof hand)}
  <Field {label}>
    {#snippet children(link)}<Input {...link} type="number" min={1} step={1} bind:value={hand[key]} />{/snippet}
  </Field>
{/snippet}

{#if ordered !== null}
  <OrderProgress {api} order={ordered} {ondone} {pollMs} />
{:else if plan !== null && account !== undefined}
  <ConfirmServers {api} {account} {plan} {busy} {problem} onconfirm={() => void confirm()} onlimited={() => { onlimited(); void makePlan(); }} onback={() => { plan = null; problem = null; }} />
{:else}
<form onsubmit={order} novalidate>
  {#if accounts.length > 1}
    <Field label="Account">
      {#snippet children(link)}
        <Select {...link} value={accountId} onchange={(event) => { chosenAccount = event.currentTarget.value; }}>
          {#each accounts as one (one.id)}<option value={one.id}>{one.label}</option>{/each}
        </Select>
      {/snippet}
    </Field>
  {/if}
  {#if options !== null}
    <Field label="How many" error={wrongCount ?? undefined}>
      {#snippet children(link)}<Input {...link} type="number" min={1} max={MOST_AT_ONCE} step={1} bind:value={count} />{/snippet}
    </Field>
    <Field label="Name" error={wrongName ?? undefined} {...(many ? { constraint: `The servers are called ${name.trim() || BASE}-1, ${name.trim() || BASE}-2 and so on.` } : {})}>
      {#snippet children(link)}<Input {...link} autocomplete="off" autocapitalize="off" spellcheck="false" maxlength={63} value={name} oninput={(event) => { typed = event.currentTarget.value; }} />{/snippet}
    </Field>
    <Field label="Location">
      {#snippet children(link)}
        <Select {...link} value={place} onchange={(event) => { chosenPlace = event.currentTarget.value; }}>
          {#each options?.locations ?? [] as one (one.id)}<option value={one.id}>{one.name}</option>{/each}
        </Select>
      {/snippet}
    </Field>
    {#if byHand}
      <div class="amounts">{@render amount('CPU cores', 'cores')}{@render amount('Memory (MB)', 'memoryMb')}{@render amount('Disk (GB)', 'diskGb')}</div>
    {:else if size === undefined}
      <p>Nothing is for sale in this location now.</p>
    {:else}
      <Field label="Size">
        {#snippet children(link)}
          <Select wrap {...link} value={size.id} onchange={(event) => { chosenSize = event.currentTarget.value; }}>
            {#each sizes as one (one.id)}<option value={one.id}>{one.words}</option>{/each}
          </Select>
        {/snippet}
      </Field>
    {/if}
    <Field label="System">
      {#snippet children(link)}
        <Select {...link} value={image?.id} onchange={(event) => { chosenImage = event.currentTarget.value; }}>
          {#each images as one (one.id)}<option value={one.id}>{one.name}</option>{/each}
        </Select>
      {/snippet}
    </Field>
    {#if options.sshKeys.length > 0}
      <Field label="SSH key (optional)">
        {#snippet children(link)}
          <Select {...link} bind:value={sshKey}>
            <option value="">None</option>
            {#each options?.sshKeys ?? [] as key (key.id)}<option value={key.id}>{key.name}</option>{/each}
          </Select>
        {/snippet}
      </Field>
    {/if}
    <EndingField bind:ending />
    {#if byHand}
      <p>It runs on your own hardware.</p>
    {:else if size !== undefined}
      <p class="price">{priceOf(size, options.currency) ?? `${account?.provider.name ?? 'The provider'} does not say the price here. Look at its price list first.`}</p>
      {#if many && totalOf(size, options.currency, count ?? 1) !== null}<p class="price">{totalOf(size, options.currency, count ?? 1)}</p>{/if}
      <p>Before tax. {account?.provider.name} bills you until {many ? 'each server' : 'the server'} is deleted.</p>
    {/if}
  {:else if problem === null}
    <p role="status">Reading what the account can make…</p>
  {/if}
  {#if problem !== null}<p role="alert">{problem.message}</p>{/if}
  <div class="actions">
    <FormButton aria-disabled={busy} onclick={oncancel}>Back</FormButton>
    <FormButton type="submit" tone="primary" {busy} aria-disabled={!ready}>{many ? 'See the total' : 'Make server'}</FormButton>
  </div>
</form>
{/if}

<style>
  form {
    container-type: inline-size;
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: var(--space-3);
  }

  .amounts {
    display: grid;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    gap: var(--space-2);
  }

  .actions {
    display: flex;
    gap: var(--space-2);
  }

  p {
    margin: 0;
    color: var(--text-secondary);
    font-size: var(--text-sm);
  }

  .price {
    color: var(--text-primary);
  }

  [role='alert'] {
    color: var(--status-down);
  }
</style>
