<script lang="ts">
  import type { Snippet } from 'svelte';
  import StateMark from './StateMark.svelte';
  import FormButton from '$lib/forms/FormButton.svelte';

  interface Props {
    message: string;
    retryLabel?: string;
    onRetry: () => void;
    cause?: Snippet;
  }

  const { message, retryLabel = 'Try again', onRetry, cause }: Props = $props();
</script>

<!-- UI-030. The text keeps the text colour: --status-down text is under 4.5:1 (MAT-005). -->
<div class="error" role="alert">
  <StateMark icon="carbon:warning" tone="warning" />
  <p>{message}</p>
  <div class="next">
    <FormButton onclick={onRetry}>{retryLabel}</FormButton>
    {#if cause}{@render cause()}{/if}
  </div>
</div>

<style>
  .error {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: var(--space-2);
    padding: var(--space-6) var(--space-4);
    text-align: center;
  }

  p {
    max-inline-size: 42ch;
    text-wrap: balance;
    overflow-wrap: anywhere;
    margin: 0;
    line-height: var(--leading-normal);
  }

  .next {
    display: flex;
    flex-wrap: wrap;
    justify-content: center;
    align-items: center;
    gap: var(--space-2);
    margin-block-start: var(--space-2);
  }
</style>
