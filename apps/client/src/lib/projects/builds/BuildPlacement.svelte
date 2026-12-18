<script lang="ts">
  import Field from '$lib/forms/field/Field.svelte';
  import FormButton from '$lib/forms/FormButton.svelte';
  import Select from '$lib/forms/input/Select.svelte';
  import type { BuildNodePin } from './placement.svelte';
  import { targetWords } from './records';

  const { pin }: { pin: BuildNodePin } = $props();
  const pinned = $derived(pin.placement?.pinned);
  const candidates = $derived(pin.placement?.candidates ?? []);
  const selected = $derived(candidates.find((node) => node.id === pin.selected));
  const unavailable = $derived(pinned && !candidates.some((node) => node.id === pinned.id) ? pinned : null);
  function label(node: (typeof candidates)[number]): string {
    const target = node.target ? targetWords[node.target] : 'Unknown target';
    return `${node.name} · ${target}${node.privateCheckout ? ' · Private checkout' : ''}`;
  }
  const hint = $derived(pin.placement === null
    ? 'Source images only. Refresh to check the saved pin.'
    : pin.error && pin.hasChanges
    ? 'Selection unconfirmed. Refresh to check the saved pin.'
    : pin.error
    ? 'Source images only. Last known settings shown. Refresh before building.'
    : pin.hasChanges
    ? 'Save this selection to use it for source images.'
    : 'Source images only. Availability is checked when work is assigned.');
</script>

<div class="placement">
  <Field label="Build node" constraint={hint} error={pin.error}>
    {#snippet children(link)}
      <div class="controls">
        {#if pin.placement === null}
          <Select {...link} value="" disabled>
            <option value="">{pin.reading ? 'Checking build nodes…' : 'Placement unavailable'}</option>
          </Select>
        {:else}
          <Select {...link} bind:value={pin.selected}
            title={selected ? label(selected) : undefined}
            disabled={pin.reading || pin.saving}>
            <option value="">Automatic placement</option>
            {#if unavailable}
              <option value={unavailable.id} disabled>{unavailable.name} · Build support unavailable</option>
            {/if}
            {#each candidates as node (node.id)}
              <option value={node.id}>{label(node)}</option>
            {/each}
          </Select>
        {/if}
        <FormButton size="sm" disabled={!pin.hasChanges || pin.placement === null || pin.reading} busy={pin.saving}
          onclick={() => void pin.save()}>Save pin</FormButton>
        <FormButton size="sm" tone="ghost" icon="carbon:renew" label="Refresh build nodes"
          busy={pin.reading} disabled={pin.saving} onclick={() => void pin.load()} />
      </div>
    {/snippet}
  </Field>
</div>

<style>
  .placement { min-inline-size: 0; }
  .placement :global(.body) { min-inline-size: 0; justify-items: stretch; }
  .controls {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto auto;
    align-items: center;
    gap: var(--space-2);
  }
  .controls :global(.select) { inline-size: 100%; min-inline-size: 0; }
  @container (width < 30rem) {
    .controls { grid-template-columns: auto 1fr; }
    .controls :global(.select) { grid-column: 1 / -1; }
    .controls :global(button) { justify-self: start; }
  }
</style>
