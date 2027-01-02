<script lang="ts">
  import ChipPicker from '../../pickers/ChipPicker.svelte';
  import { WORKER_CAUTION_COPY } from '../words';

  interface Props {
    count: number;
    /** From this number on, the form warns. */
    caution: number;
    invalid: boolean;
  }

  let { count = $bindable(), caution, invalid }: Props = $props();
</script>

<!-- The most worker sessions of one run of a bot, under quiet words in its form (THR-293). -->
<ChipPicker label="More" value="Workers {count}" plain popup="dialog" width={4.5}>
  {#snippet panel()}
    <label class="workers">
      <span>Workers</span>
      <input type="number" min="0" data-autofocus bind:value={count} aria-invalid={invalid || undefined} />
    </label>
    <p class="quiet">The most worker sessions of one run. 0: the run works alone.</p>
    {#if count >= caution}<p class="caution" role="status">{WORKER_CAUTION_COPY}</p>{/if}
  {/snippet}
</ChipPicker>

<style>
  .workers {
    display: flex;
    gap: var(--space-3);
    align-items: center;
    justify-content: space-between;
    padding: var(--space-2);
  }

  .workers input {
    inline-size: calc(var(--space-16) * 1.1);
    min-block-size: var(--code-control-dense);
    padding: 0 var(--space-2);
    border: var(--border-thin) solid var(--border-strong);
    border-radius: var(--radius-sm);
    background: var(--surface-base);
    color: var(--text);
    font: inherit;
  }

  p {
    margin: 0;
    padding: 0 var(--space-2) var(--space-2);
    font-size: var(--code-text-meta);
    line-height: var(--leading-normal);
  }

  .quiet {
    color: var(--code-quiet-text);
  }

  .caution {
    color: var(--status-warning-text);
  }
</style>
