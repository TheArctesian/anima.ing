<script lang="ts">
  import FormButton from '$lib/forms/FormButton.svelte';
  import Field from '$lib/forms/field/Field.svelte';
  import Input from '$lib/forms/input/Input.svelte';
  import Select from '$lib/forms/input/Select.svelte';
  import type { HubError } from '$lib/hub/hub';
  import type { Account, CloudApi, Provider } from './api';

  interface Props {
    api: Pick<CloudApi, 'providers' | 'connect'>;
    replaces: Account | null;
    ondone: () => void;
    oncancel: () => void;
  }

  const { api, replaces, ondone, oncancel }: Props = $props();
  let providers = $state.raw<readonly Provider[]>([]);
  let chosen = $state('');
  let files = $state<Record<string, File | undefined>>({});
  let label = $state('');
  let values = $state<Record<string, string>>({});
  let problem = $state<HubError | null>(null);
  let busy = $state(false);
  const provider = $derived(providers.find((one) => one.key === (replaces?.provider.key ?? chosen)) ?? providers[0]);
  const valueOf = (field: Provider['fields'][number]) => values[field.key] ?? field.choices[0]?.value ?? '';
  const complete = $derived(provider?.fields.every((field) => !field.required || valueOf(field).trim() !== '') ?? false);

  async function load(): Promise<void> {
    const answer = await api.providers();
    if (answer.ok) providers = answer.value;
    else problem = answer.error;
  }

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

  async function connect(event: SubmitEvent): Promise<void> {
    event.preventDefault();
    if (busy || provider === undefined || !complete) return;
    busy = true;
    problem = null;
    const credentials = provider.fields.map((field) => ({ key: field.key, value: valueOf(field).trim() })).filter((one) => one.value !== '');
    const answer = await api.connect({ provider: provider.key, label: label.trim(), credentials, replaces: replaces?.id ?? null });
    busy = false;
    if (answer.ok) {
      values = {};
      ondone();
    } else problem = answer.error;
  }

  $effect(() => { void load(); });
</script>

<form onsubmit={connect} novalidate autocomplete="off">
  {#if provider !== undefined}
    {#if replaces === null}
      <Field label="Provider">
        {#snippet children(link)}
          <Select wrap {...link} value={provider.key} onchange={(event) => { chosen = event.currentTarget.value; values = {}; files = {}; problem = null; }}>
            {#each providers as one (one.key)}<option value={one.key}>{one.name}</option>{/each}
          </Select>
        {/snippet}
      </Field>
    {:else}
      <p>New credentials for {replaces.label}. The old ones are forgotten when {provider.name} takes these.</p>
    {/if}
    {#each provider.fields as field (provider.key + field.key)}
      <div class="field">
        <Field label={field.required ? field.label : `${field.label} (optional)`}>
          {#snippet children(link)}
            {#if field.choices.length > 0}
              <Select wrap {...link} value={valueOf(field)} onchange={(event) => { values[field.key] = event.currentTarget.value; }}>
                {#each field.choices as choice (choice.value)}<option value={choice.value}>{choice.label}</option>{/each}
              </Select>
            {:else if field.file}
              <div class="picker">
                <span aria-hidden="true">{files[field.key] ? 'Change file' : 'Choose file'}</span>
                <input {...link} type="file" onchange={(event) => void read(field.key, event.currentTarget.files?.[0])} />
              </div>
              {#if files[field.key]}<span class="filename">{files[field.key]?.name}</span>{/if}
            {:else}
              <Input {...link} type={field.secret ? 'password' : 'text'} autocomplete="off" autocapitalize="off" spellcheck="false" value={valueOf(field)} oninput={(event) => { values[field.key] = event.currentTarget.value; }} />
            {/if}
          {/snippet}
        </Field>
        <p>{field.help}</p>
        <!-- eslint-disable-next-line svelte/no-navigation-without-resolve -- a page of the provider, not a route of this app -->
        {#if field.link != null}<a href={field.link} target="_blank" rel="noopener noreferrer">Open the page of {provider.name}</a>{/if}
      </div>
    {/each}
    <Field label="Name (optional)">
      {#snippet children(link)}<Input {...link} maxlength={100} placeholder={provider.name} bind:value={label} />{/snippet}
    </Field>
    <p>This hub keeps the credentials encrypted and never shows them again.</p>
  {:else if problem === null}
    <p role="status">Reading the providers…</p>
  {/if}
  {#if problem !== null}<p role="alert">{problem.message}</p>{/if}
  <div class="actions">
    <FormButton aria-disabled={busy} onclick={oncancel}>Back</FormButton>
    <FormButton type="submit" tone="primary" {busy} aria-disabled={!complete}>{replaces === null ? 'Connect' : 'Save credentials'}</FormButton>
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

  .filename {
    font-size: var(--text-sm);
    color: var(--text);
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

  a {
    justify-self: start;
    font-size: var(--text-sm);
    color: var(--accent);
    text-underline-offset: var(--space-1);
  }

  .actions {
    flex-wrap: wrap;
    display: flex;
    gap: var(--space-2);
  }

  [role='alert'] {
    color: var(--status-down);
  }
</style>
