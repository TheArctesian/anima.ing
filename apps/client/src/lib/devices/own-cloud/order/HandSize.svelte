<script lang="ts">
  import FormButton from '$lib/forms/FormButton.svelte';
  import Field from '$lib/forms/field/Field.svelte';
  import Input from '$lib/forms/input/Input.svelte';
  import type { Choice } from '../suggested/last';
  import SizeChoice from './SizeChoice.svelte';

  /** The size of a server on the person's own hardware, which has no types and no prices. */
  let { hand = $bindable() }: { hand: Choice['hand'] } = $props();
  const step = (id: string, cores: number, memoryMb: number, diskGb: number) => ({ id, words: id, cores, memoryMb, diskGb, hourly: null, monthly: null });
  const STEPS = [step('Small', 2, 2048, 20), step('Medium', 4, 4096, 40), step('Large', 8, 8192, 80)];
  let typing = $state(false);
  const chosen = $derived(STEPS.find((one) => one.cores === hand.cores && one.memoryMb === hand.memoryMb && one.diskGb === hand.diskGb) ?? step('Yours', hand.cores, hand.memoryMb, hand.diskGb));

  function choose(id: string): void {
    const found = STEPS.find((one) => one.id === id);
    if (found !== undefined) hand = { cores: found.cores, memoryMb: found.memoryMb, diskGb: found.diskGb };
  }
</script>

{#snippet amount(label: string, key: keyof typeof hand)}
  <Field {label}>
    {#snippet children(link)}<Input {...link} type="number" min={1} step={1} bind:value={hand[key]} />{/snippet}
  </Field>
{/snippet}

<SizeChoice sizes={STEPS} {chosen} currency="" onchoose={choose} />
<div><FormButton icon="carbon:settings-adjust" size="sm" tone="ghost" aria-expanded={typing} onclick={() => { typing = !typing; }}>Exact size</FormButton></div>
{#if typing}<div class="amounts">{@render amount('CPU cores', 'cores')}{@render amount('Memory (MB)', 'memoryMb')}{@render amount('Disk (GB)', 'diskGb')}</div>{/if}

<style>
  .amounts {
    display: grid;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    gap: var(--space-2);
  }
</style>
