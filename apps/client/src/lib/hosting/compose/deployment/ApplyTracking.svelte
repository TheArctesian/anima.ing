<script lang="ts">
  import FormButton from '$lib/forms/FormButton.svelte';
  import Input from '$lib/forms/input/Input.svelte';

  interface Props {
    tracking: HTMLDivElement | undefined;
    trackId: string;
    reading: boolean;
    sending: boolean;
    readStatus: (id: string) => Promise<void>;
  }

  let { tracking = $bindable(), trackId = $bindable(), reading, sending, readStatus }: Props = $props();
</script>

<details>
  <summary>Track an apply</summary>
  <div class="track" bind:this={tracking}>
    <label class="field">Apply ID<Input bind:value={trackId} /></label>
    <FormButton size="sm" busy={reading} aria-disabled={sending || trackId.trim() === ''} onclick={() => void readStatus(trackId)}>Check status</FormButton>
  </div>
</details>

<style>
  summary {
    font-size: var(--text-sm);
    margin-block: var(--space-3) var(--space-2);
    color: var(--text-secondary);
    cursor: pointer;
  }

  .track {
    display: flex;
    flex-wrap: wrap;
    align-items: end;
    gap: var(--space-2);
  }

  .field {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    flex: 1 1 14rem;
    min-inline-size: 0;
    gap: var(--space-2);
    font-size: var(--text-sm);
  }
</style>
