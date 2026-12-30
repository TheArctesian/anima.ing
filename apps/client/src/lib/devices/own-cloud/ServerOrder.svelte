<script lang="ts">
  import FormButton from '$lib/forms/FormButton.svelte';
  import Field from '$lib/forms/field/Field.svelte';
  import Input from '$lib/forms/input/Input.svelte';
  import Select from '$lib/forms/input/Select.svelte';
  import type { HubError } from '$lib/hub/hub';
  import type { Account, CloudApi, Options } from './api';
  import { KEEP, type Ending } from './ending';
  import EndingField from './EndingField.svelte';
  import { imagesIn, nameProblem, priceOf, sizesIn } from './offer';

  interface Props {
    api: Pick<CloudApi, 'options' | 'create'>;
    accounts: readonly Account[];
    ondone: () => void;
    oncancel: () => void;
  }

  const { api, accounts, ondone, oncancel }: Props = $props();
  let chosenAccount = $state('');
  let options = $state.raw<Options | null>(null);
  let name = $state('');
  let chosenPlace = $state('');
  let chosenSize = $state('');
  let chosenImage = $state('');
  let sshKey = $state('');
  let ending = $state.raw<Ending>(KEEP);
  let hand = $state({ cores: 2, memoryMb: 2048, diskGb: 20 });
  let wrongName = $state<string | null>(null);
  let problem = $state<HubError | null>(null);
  let busy = $state(false);

  const account = $derived(accounts.find((one) => one.id === chosenAccount) ?? accounts[0]);
  const byHand = $derived(account?.provider.sizedByHand ?? false);
  const place = $derived(options?.locations.find((one) => one.id === chosenPlace)?.id ?? options?.locations[0]?.id ?? '');
  const sizes = $derived(options === null ? [] : sizesIn(options, place));
  const size = $derived(sizes.find((one) => one.id === chosenSize) ?? sizes[0]);
  const images = $derived(options === null ? [] : imagesIn(options, place));
  const image = $derived(images.find((one) => one.id === chosenImage) ?? images[0]);
  const ready = $derived(place !== '' && image !== undefined && (byHand || size !== undefined) && name.trim() !== '');

  async function load(id: string): Promise<void> {
    options = null;
    problem = null;
    const answer = await api.options(id);
    if (id !== account?.id) return;
    if (answer.ok) options = answer.value;
    else problem = answer.error;
  }

  async function order(event: SubmitEvent): Promise<void> {
    event.preventDefault();
    if (busy || !ready || account === undefined || image === undefined) return;
    wrongName = nameProblem(name.trim());
    if (wrongName !== null) return;
    busy = true;
    problem = null;
    const answer = await api.create({
      account: account.id, name: name.trim(), location: place, image: image.id, sshKeys: sshKey === '' ? [] : [sshKey], end: ending.input,
      ...(byHand ? { size: { ...hand } } : { type: size?.id ?? null }),
    });
    busy = false;
    if (answer.ok) ondone();
    else problem = answer.error;
  }

  const accountId = $derived(account?.id);
  $effect(() => { if (accountId !== undefined) void load(accountId); });
</script>

{#snippet amount(label: string, key: keyof typeof hand)}
  <Field {label}>
    {#snippet children(link)}<Input {...link} type="number" min={1} step={1} bind:value={hand[key]} />{/snippet}
  </Field>
{/snippet}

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
    <Field label="Name" error={wrongName ?? undefined}>
      {#snippet children(link)}<Input {...link} autocomplete="off" autocapitalize="off" spellcheck="false" maxlength={63} placeholder="web-1" bind:value={name} />{/snippet}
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
      <p>Before tax. {account?.provider.name} bills you until the server is deleted.</p>
    {/if}
  {:else if problem === null}
    <p role="status">Reading what the account can make…</p>
  {/if}
  {#if problem !== null}<p role="alert">{problem.message}</p>{/if}
  <div class="actions">
    <FormButton aria-disabled={busy} onclick={oncancel}>Back</FormButton>
    <FormButton type="submit" tone="primary" {busy} aria-disabled={!ready}>Make server</FormButton>
  </div>
</form>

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
