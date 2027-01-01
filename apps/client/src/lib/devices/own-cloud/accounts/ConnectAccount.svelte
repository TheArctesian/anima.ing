<script lang="ts">
  import FormButton from '$lib/forms/FormButton.svelte';
  import Field from '$lib/forms/field/Field.svelte';
  import Input from '$lib/forms/input/Input.svelte';
  import Select from '$lib/forms/input/Select.svelte';
  import type { HubError } from '$lib/hub/hub';
  import Icon from '$lib/icons/Icon.svelte';
  import ActionLink from '$lib/forms/ActionLink.svelte';
  import type { Account, CloudApi, Provider } from '../api';
  import Tile from '../order/Tile.svelte';
  import { byDistance, here } from '../suggested/near';
  import PasteBox from './PasteBox.svelte';
  import SetupSteps from './SetupSteps.svelte';

  /** A second place on this computer that can take the same credentials, when the person asks for it. */
  interface Also {
    readonly label: string;
    readonly save: (credentials: Readonly<Record<string, string>>) => Promise<unknown>;
  }

  interface Props {
    api: Pick<CloudApi, 'connect'>;
    provider: Provider;
    replaces: Account | null;
    also?: Also | undefined;
    /** Gets the ID of the account that the hub connected. */
    ondone: (account: string) => void;
    /** Without it the form is the first thing of its page, and there is nothing to go back to. */
    oncancel?: () => void;
  }

  const { api, provider, replaces, also, ondone, oncancel }: Props = $props();
  let label = $state('');
  let values = $state<Record<string, string>>({});
  let problem = $state<HubError | null>(null);
  let busy = $state(false);
  let files = $state<Record<string, File | undefined>>({});
  let wanted = $state(false);
  let naming = $state(false);
  const group = $props.id();
  /** More places than this are a list. */
  const MOST_TILES = 4;
  type FormField = Provider['fields'][number];
  /** A region starts with the one nearest to the person. */
  const firstOf = (field: FormField) => byDistance(field.choices.map((one) => ({ id: one.value, name: one.label })), here())[0]?.id ?? '';
  const valueOf = (field: FormField) => values[field.key] ?? firstOf(field);
  const chosen = $derived(provider.fields.filter((field) => field.choices.length > 0).map(valueOf));
  const setup = $derived(provider.setups?.find((one) => one.choice == null || chosen.includes(one.choice)));
  /** One paste gives several values, or the output of a command (CVM-036); one token has its own field. */
  const pastes = $derived(setup !== undefined && (setup.command != null || provider.fields.filter((field) => field.pasted === true && field.required).length > 1));
  let byHand = $state(false);
  /** The text that the provider showed. It holds secrets (LOG-007). */
  let pasted = $state<string | null>(null);
  const pasting = $derived(pastes && !byHand);
  const fields = $derived(pasting ? provider.fields.filter((field) => field.pasted !== true) : provider.fields);
  const complete = $derived((!pasting || pasted !== null) && fields.every((field) => !field.required || valueOf(field).trim() !== ''));

  async function read(key: string, file: File | undefined): Promise<void> {
    problem = null;
    values[key] = '';
    files[key] = file;
    if (file === undefined) return;
    try {
      const value = await file.text();
      if (files[key] === file) values[key] = value;
    } catch {
      if (files[key] === file) problem = { code: 'INTERNAL', message: 'This file cannot be read.' };
    }
  }

  /** Tests what was pasted at once, when nothing else is missing. */
  function take(text: string): void {
    pasted = text;
    void connect();
  }

  /** A pasted token is complete, so it is tested at once. */
  function takeInto(field: FormField, text: string): void {
    values[field.key] = text.trim();
    void connect();
  }

  const isToken = (field: FormField): boolean => setup !== undefined && !pasting && !pastes && field.secret && !field.file && field.choices.length === 0;
  /** The paste sends the form, so it needs no button until a value was typed or refused. */
  const pastesOnly = $derived(pasting || fields.some(isToken));

  async function connect(event?: SubmitEvent): Promise<void> {
    event?.preventDefault();
    if (busy || !complete) return;
    busy = true;
    problem = null;
    const credentials = fields.map((field) => ({ key: field.key, value: valueOf(field).trim() })).filter((one) => one.value !== '');
    const answer = await api.connect({ provider: provider.key, label: label.trim(), credentials, replaces: replaces?.id ?? null, ...(pasting ? { pasted } : {}) });
    if (answer.ok && wanted) await also?.save(Object.fromEntries(credentials.map((one) => [one.key, one.value])));
    busy = false;
    if (answer.ok) {
      values = {};
      files = {};
      pasted = null;
      ondone(answer.value);
    } else problem = answer.error;
  }
</script>

{#snippet entry(field: FormField)}
  {#if isToken(field)}
    <PasteBox label={field.label} hint={field.help} {busy} failed={problem !== null} onpasted={(text) => { takeInto(field, text); }} ontyped={(text) => { values[field.key] = text; }} />
  {:else if field.choices.length > 0 && field.choices.length <= MOST_TILES}
    <div class="tiles" role="radiogroup" aria-label={field.label}>
      {#each field.choices as choice (choice.value)}
        <Tile group="{group}-{field.key}" value={choice.value} chosen={choice.value === valueOf(field)} onchoose={() => { values[field.key] = choice.value; }}><Icon name="carbon:earth" size="sm" />{choice.label}</Tile>
      {/each}
    </div>
  {:else}
    <div class="field">
      <Field label={field.required ? field.label : `${field.label} (optional)`}>
        {#snippet children(link)}
          {#if field.choices.length > 0}
            <Select wrap {...link} value={valueOf(field)} onchange={(event) => { values[field.key] = event.currentTarget.value; }}>
              {#each field.choices as choice (choice.value)}<option value={choice.value}>{choice.label}</option>{/each}
            </Select>
          {:else if field.file}
            <div class="picker">
              <span aria-hidden="true"><Icon name="carbon:document" size="sm" />{files[field.key]?.name ?? 'Choose file'}</span>
              <input {...link} type="file" onchange={(event) => void read(field.key, event.currentTarget.files?.[0])} />
            </div>
          {:else}
            <Input {...link} type={field.secret ? 'password' : 'text'} autocomplete="off" autocapitalize="off" spellcheck="false" value={valueOf(field)} oninput={(event) => { values[field.key] = event.currentTarget.value; }} />
          {/if}
        {/snippet}
      </Field>
      <p>{field.help}</p>
      {#if field.link != null && setup === undefined}<ActionLink icon="carbon:login" href={field.link} target="_blank" rel="noopener noreferrer">Open {provider.name}</ActionLink>{/if}
    </div>
  {/if}
{/snippet}

<form onsubmit={connect} novalidate autocomplete="off">
  {#if replaces !== null}
    <p>New credentials for {replaces.label}. The old ones are forgotten when {provider.name} takes these.</p>
  {/if}
  {#each fields.filter((field) => field.choices.length > 0) as field (field.key)}{@render entry(field)}{/each}
  {#if setup !== undefined}<SetupSteps {provider} {setup} />{/if}
  <!-- Before the key, because a paste is tested at once. -->
  {#if also !== undefined}<label class="also"><input type="checkbox" bind:checked={wanted} />{also.label}</label>{/if}
  {#each fields.filter((field) => field.choices.length === 0) as field (field.key)}{@render entry(field)}{/each}
  {#if pasting && setup !== undefined}
    <PasteBox label="What {provider.name} shows" hint={setup.command == null ? 'Copy all the keys together. The hub finds each one and tests them at once.' : 'Copy all that the command prints. The hub finds the values and tests them at once.'} {busy} failed={problem !== null} onpasted={take} />
  {/if}
  {#if problem !== null}<p role="alert">{problem.message}</p>{/if}
  {#if naming}
    <Field label="Name (optional)">
      {#snippet children(link)}<Input {...link} maxlength={100} placeholder={provider.name} bind:value={label} />{/snippet}
    </Field>
  {/if}
  <p class="kept"><Icon name="carbon:locked" size="sm" />This hub keeps the credentials encrypted and never shows them again.</p>
  <div class="actions">
    {#if oncancel !== undefined}<FormButton icon="carbon:arrow-left" label="Back" aria-disabled={busy} onclick={oncancel} />{/if}
    {#if !pastesOnly || complete}<FormButton icon="carbon:connect" type="submit" tone="primary" {busy} aria-disabled={!complete}>{replaces === null ? 'Connect' : 'Save credentials'}</FormButton>{/if}
    {#if !naming}<FormButton icon="carbon:tag" tone="ghost" onclick={() => { naming = true; }}>Name it</FormButton>{/if}
    {#if pastes}<FormButton icon={byHand ? 'carbon:paste' : 'carbon:edit'} tone="ghost" onclick={() => { byHand = !byHand; pasted = null; }}>{byHand ? 'Use one paste' : 'Give each value by hand'}</FormButton>{/if}
  </div>
</form>

<style>
  form,
  .field,
  form :global(.field.stacked),
  form :global(.field.stacked > .body) {
    min-inline-size: 0;
    grid-template-columns: minmax(0, 1fr);
    overflow-wrap: anywhere;
  }

  .picker {
    position: relative;
    display: grid;
    place-items: center;
    inline-size: 100%;
    min-block-size: var(--target-min-touch);
    padding-block: var(--space-2);
    border: var(--border-thin) dashed var(--border-strong);
    border-radius: var(--radius-control);
    background: var(--surface-base);
    color: var(--accent);
    font-weight: var(--weight-medium);
  }

  .picker:focus-within {
    outline: var(--border-focus) solid var(--focus-ring);
    outline-offset: var(--border-thin);
  }

  .picker input {
    position: absolute;
    inset: 0;
    inline-size: 100%;
    block-size: 100%;
    opacity: 0;
    cursor: pointer;
  }

  .picker span,
  .kept,
  .also {
    display: flex;
    align-items: center;
    gap: var(--space-2);
  }

  .tiles {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2);
  }

  form {
    container-type: inline-size;
    display: grid;
    gap: var(--space-3);
  }

  .field {
    display: grid;
    gap: var(--space-1);
  }

  p {
    margin: 0;
    color: var(--text-secondary);
    font-size: var(--text-sm);
  }

  .also {
    min-block-size: var(--target-min-desktop);
    font-size: var(--text-sm);
  }

  .actions {
    flex-wrap: wrap;
    display: flex;
    gap: var(--space-2);
  }

  @media (max-width: 767.98px) {
    .actions :global(button) {
      min-block-size: var(--target-min-touch);
      max-inline-size: 100%;
      block-size: auto;
      padding-block: var(--space-1);
      white-space: normal;
      overflow-wrap: anywhere;
    }
  }

  [role='alert'] {
    color: var(--status-down);
  }
</style>
