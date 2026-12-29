<script lang="ts">
  import Field from '$lib/forms/field/Field.svelte';
  import Select from '$lib/forms/input/Select.svelte';
  import { ENDINGS, IDLE_RULE, isIdle, KEEP, type Ending } from './ending';

  interface Props {
    ending: Ending;
  }

  let { ending = $bindable() }: Props = $props();
</script>

<Field label="Delete it automatically">
  {#snippet children(link)}
    <Select {...link} value={ending.key} onchange={(event) => { ending = ENDINGS.find((one) => one.key === event.currentTarget.value) ?? KEEP; }}>
      {#each ENDINGS as one (one.key)}<option value={one.key}>{one.words}</option>{/each}
    </Select>
  {/snippet}
</Field>
{#if ending !== KEEP}<p>Anima deletes the server and its disk without asking again.{isIdle(ending) ? ` ${IDLE_RULE}` : ''}</p>{/if}

<style>
  p {
    margin: 0;
    color: var(--text-secondary);
    font-size: var(--text-sm);
  }
</style>
