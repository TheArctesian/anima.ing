<script lang="ts">
  import { untrack } from 'svelte';
  import type { DnsRecordKind } from '$lib/hub/generated/graphql';
  import Field from '$lib/forms/field/Field.svelte';
  import FormButton from '$lib/forms/FormButton.svelte';
  import Input from '$lib/forms/input/Input.svelte';
  import Select from '$lib/forms/input/Select.svelte';
  import type { Domain } from '../grouping';
  import type { DomainsStore } from '../store.svelte';
  import { RECORD_KINDS, type RecordDraft } from './draft';

  /** The hub checks the record. This form writes nothing: the review comes next. */
  const { dns, domain, draft, problem = '', onclose }: { dns: DomainsStore; domain: Domain; draft: RecordDraft; problem?: string; onclose: () => void } = $props();
  let kind = $state<DnsRecordKind>(untrack(() => draft.kind));
  let name = $state(untrack(() => draft.name));
  let value = $state(untrack(() => draft.value));
  let sending = $state(false);
  let lacks = $state('');
  const kept = $derived(draft.replaces !== null);
  const VALUES: Record<DnsRecordKind, string> = {
    A: 'The IPv4 address that visitors reach.',
    AAAA: 'The IPv6 address that visitors reach.',
    CNAME: 'The full name that this name points to.',
    TXT: 'The text of the record.',
  };
  const hint = $derived(draft.like !== undefined && value === draft.value ? `The same address as ${draft.like}.` : VALUES[kind]);

  async function review(event: SubmitEvent): Promise<void> {
    event.preventDefault();
    if (sending) return;
    lacks = name.trim() === '' ? 'Type a name.' : value.trim() === '' ? 'Type a value.' : '';
    if (lacks !== '') return;
    sending = true;
    await dns.review(domain, { kind, name: name.trim(), value: value.trim(), replaces: draft.replaces });
    sending = false;
  }
</script>

<form onsubmit={(event) => void review(event)} novalidate>
  <div class="cols">
    <Field label="Type">
      {#snippet children(link)}
        <Select {...link} bind:value={kind} disabled={kept || sending}>{#each RECORD_KINDS as each (each)}<option value={each}>{each}</option>{/each}</Select>
      {/snippet}
    </Field>
    <Field label="Name">
      {#snippet children(link)}<Input {...link} mono spellcheck="false" autocapitalize="off" placeholder="wiki.{domain.name}" bind:value={name} data-autofocus={draft.name === '' ? '' : undefined} disabled={kept || sending} />{/snippet}
    </Field>
  </div>
  <Field label="Value" constraint={hint} error={lacks || problem}>
    {#snippet children(link)}<Input {...link} mono spellcheck="false" autocapitalize="off" bind:value data-autofocus={draft.name === '' ? undefined : ''} disabled={sending} />{/snippet}
  </Field>
  <div class="ends">
    <FormButton onclick={onclose} disabled={sending}>Cancel</FormButton>
    <FormButton type="submit" tone="primary" busy={sending}>Review</FormButton>
  </div>
</form>

<style>
  form { display: grid; gap: var(--space-4); }
  .cols { display: grid; grid-template-columns: calc(var(--space-16) * 1.75) minmax(0, 1fr); gap: var(--space-3); }
  form :global(:is(input, .select)) { inline-size: 100%; }
  .ends { display: flex; flex-wrap: wrap; justify-content: space-between; gap: var(--space-2); }
</style>
