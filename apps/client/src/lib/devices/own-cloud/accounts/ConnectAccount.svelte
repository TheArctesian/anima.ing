<script lang="ts">
  import FormButton from '$lib/forms/FormButton.svelte';
  import Field from '$lib/forms/field/Field.svelte';
  import Input from '$lib/forms/input/Input.svelte';
  import Select from '$lib/forms/input/Select.svelte';
  import type { HubError } from '$lib/hub/hub';
  import type { Account, CloudApi, Provider } from '../api';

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
    ondone: () => void;
    /** Without it the form is the first thing of its page, and there is nothing to go back to. */
    oncancel?: () => void;
  }

  const { api, provider, replaces, also, ondone, oncancel }: Props = $props();
  let label = $state('');
  let values = $state<Record<string, string>>({});
  let problem = $state<HubError | null>(null);
  let busy = $state(false);
  let wanted = $state(false);
  const valueOf = (field: Provider['fields'][number]) => values[field.key] ?? field.choices[0]?.value ?? '';
  const complete = $derived(provider.fields.every((field) => !field.required || valueOf(field).trim() !== ''));

  async function read(key: string, file: File | undefined): Promise<void> {
    problem = null;
    values[key] = '';
    if (file === undefined) return;
    try {
      values[key] = await file.text();
    } catch {
      problem = { code: 'INTERNAL', message: 'This file cannot be read.' };
    }
  }

  async function connect(event: SubmitEvent): Promise<void> {
    event.preventDefault();
    if (busy || !complete) return;
    busy = true;
    problem = null;
    const credentials = provider.fields.map((field) => ({ key: field.key, value: valueOf(field).trim() })).filter((one) => one.value !== '');
    const answer = await api.connect({ provider: provider.key, label: label.trim(), credentials, replaces: replaces?.id ?? null });
    if (answer.ok && wanted) await also?.save(Object.fromEntries(credentials.map((one) => [one.key, one.value])));
    busy = false;
    if (answer.ok) {
      values = {};
      ondone();
    } else problem = answer.error;
  }
</script>

<form onsubmit={connect} novalidate autocomplete="off">
  {#if replaces !== null}
    <p>New credentials for {replaces.label}. The old ones are forgotten when {provider.name} takes these.</p>
  {/if}
  {#each provider.fields as field (field.key)}
    <div class="field">
      <Field label={field.required ? field.label : `${field.label} (optional)`}>
        {#snippet children(link)}
          {#if field.choices.length > 0}
            <Select {...link} value={valueOf(field)} onchange={(event) => { values[field.key] = event.currentTarget.value; }}>
              {#each field.choices as choice (choice.value)}<option value={choice.value}>{choice.label}</option>{/each}
            </Select>
          {:else if field.file}
            <input {...link} type="file" onchange={(event) => void read(field.key, event.currentTarget.files?.[0])} />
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
  {#if also !== undefined}<label><input type="checkbox" bind:checked={wanted} /> {also.label}</label>{/if}
  <p>This hub keeps the credentials encrypted and never shows them again.</p>
  {#if problem !== null}<p role="alert">{problem.message}</p>{/if}
  <div class="actions">
    {#if oncancel !== undefined}<FormButton aria-disabled={busy} onclick={oncancel}>Back</FormButton>{/if}
    <FormButton type="submit" tone="primary" {busy} aria-disabled={!complete}>{replaces === null ? 'Connect' : 'Save credentials'}</FormButton>
  </div>
</form>

<style>
  form {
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

  label {
    font-size: var(--text-sm);
  }

  .actions {
    display: flex;
    gap: var(--space-2);
  }

  [role='alert'] {
    color: var(--status-down);
  }
</style>
