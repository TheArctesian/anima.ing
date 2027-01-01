<script lang="ts">
  import { untrack } from 'svelte';
  import Field from '$lib/forms/field/Field.svelte';
  import Input from '$lib/forms/input/Input.svelte';
  import Select from '$lib/forms/input/Select.svelte';
  import { fullName, partsOf } from './name';

  interface Props {
    name: string;
    /** The domains of the connected DNS accounts. */
    domains: readonly string[];
    /** The domain that a new name starts with; empty for the first one. */
    domain: string;
    onchange: (name: string) => void;
  }

  const { name, domains, domain: start, onchange }: Props = $props();
  const first = untrack(() => name === '' ? { host: '', domain: start === '' ? (domains[0] ?? '') : start } : partsOf(name, domains));
  let host = $state(first.host);
  let domain = $state(first.domain);

  function change(): void {
    onchange(host.trim() === '' && domain !== '' && name === '' ? '' : fullName({ host, domain }));
  }
</script>

<div class:split={domains.length > 0}>
  <Field label="Name" constraint={domains.length > 0 ? undefined : 'A name of a domain that you own. Not a wildcard, not a name of the hub.'}>
    {#snippet children(link)}
      <Input {...link} mono spellcheck="false" autocapitalize="off" placeholder={domain === '' ? 'wiki.example.com' : 'wiki'} bind:value={host} oninput={change} />
    {/snippet}
  </Field>
  {#if domains.length > 0}
    <Field label="Domain">
      {#snippet children(link)}
        <Select {...link} bind:value={domain} onchange={change}>
          {#each domains as each (each)}<option value={each}>.{each}</option>{/each}
          <option value="">Another domain</option>
        </Select>
      {/snippet}
    </Field>
  {/if}
</div>

<style>
  div :global(:is(input, .select)) { inline-size: 100%; }
  .split { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); align-items: start; gap: var(--space-3); }
</style>
