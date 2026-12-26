<script lang="ts">
  import { onDestroy } from 'svelte';
  import type { LiveThreads } from '$lib/agent-threads/live/live.svelte';
  import type { CommandReceipt } from '$lib/agent-threads/live/wire/execution';
  import Section from '../row/Section.svelte';

  const { live, thread }: { live: LiveThreads; thread: string } = $props();

  type Reading =
    | { readonly phase: 'idle' | 'loading' | 'unsupported' | 'unavailable' }
    | { readonly phase: 'ready'; readonly receipts: readonly CommandReceipt[] };

  const RESULTS: Readonly<Record<CommandReceipt['result'], string>> = {
    effects_unconfirmed: 'Effects unconfirmed',
    reported_success: 'Provider reported success',
    reported_failure: 'Provider reported failure',
  };

  let reading = $state<Reading>({ phase: 'idle' });
  let summary: HTMLElement;
  let active = true;
  onDestroy(() => { active = false; });

  async function load(): Promise<void> {
    if (reading.phase === 'loading') return;
    reading = { phase: 'loading' };
    const version = await live.call({ call: 'version' });
    if (!active) return;
    if (!version.ok || version.outcome.outcome !== 'version') {
      reading = { phase: 'unavailable' };
      return;
    }
    if (version.outcome.executionReceipts !== true) {
      reading = { phase: 'unsupported' };
      return;
    }
    const result = await live.call({ call: 'execution_receipts', thread });
    if (active) {
      reading = result.ok && result.outcome.outcome === 'execution_receipts' && result.outcome.thread === thread
        ? { phase: 'ready', receipts: result.outcome.receipts }
        : { phase: 'unavailable' };
    }
  }

  function retry(event: MouseEvent): void {
    // Loading removes the button. Keep keyboard focus inside the disclosure.
    if (event.currentTarget === document.activeElement) summary.focus();
    void load();
  }

  function toggle(event: Event): void {
    if (event.currentTarget instanceof HTMLDetailsElement && event.currentTarget.open && reading.phase === 'idle') void load();
  }
</script>

<Section label="Run history">
  <details ontoggle={toggle}>
    <summary bind:this={summary}>Saved command results</summary>
    {#if reading.phase === 'loading'}
      <p role="status">Reading saved command results…</p>
    {:else if reading.phase === 'unsupported'}
      <p>The connected runner does not provide saved command results.</p>
    {:else if reading.phase === 'unavailable'}
      <p role="status">Saved command results are unavailable.</p>
      <button type="button" onclick={retry}>Try again</button>
    {:else if reading.phase === 'ready'}
      {#if reading.receipts.length === 0}
        <p>No saved command results for this thread.</p>
      {:else}
        <ol>
          {#each reading.receipts as receipt (receipt.attempt)}
            <li>{RESULTS[receipt.result]}</li>
          {/each}
        </ol>
      {/if}
    {/if}
  </details>
</Section>

<style>
  details {
    padding-inline: var(--space-2);
    color: var(--code-quiet-text);
    font-size: var(--code-text-meta);
  }

  summary {
    padding-block: var(--space-1);
    cursor: pointer;
  }

  summary:focus-visible,
  button:focus-visible {
    outline: var(--border-focus) solid var(--focus-ring);
  }

  button {
    padding: var(--space-1) var(--space-2);
    border: var(--border-thin) solid var(--border-subtle);
    border-radius: var(--radius-md);
    background: var(--surface-raised);
    color: var(--text);
    font: inherit;
    cursor: pointer;
  }

  @media (any-pointer: coarse), (width < 40rem) {
    summary {
      box-sizing: border-box;
      padding-block: var(--space-3);
      min-block-size: var(--target-min-touch);
    }

    button {
      min-block-size: var(--target-min-touch);
    }
  }
</style>
