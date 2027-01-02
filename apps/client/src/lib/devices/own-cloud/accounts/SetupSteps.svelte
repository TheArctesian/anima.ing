<script lang="ts">
  import FormButton from '$lib/forms/FormButton.svelte';
  import Icon from '$lib/icons/Icon.svelte';
  import ActionLink from '$lib/forms/ActionLink.svelte';
  import type { Provider, Setup } from '../api';

  interface Props {
    provider: Provider;
    /** The way to the credentials in the chosen region of the provider (CVM-036). */
    setup: Setup;
  }

  const { provider, setup }: Props = $props();
  /** A person can read all of the command before it runs in their account. */
  let whole = $state(false);
  let copied = $state<'no' | 'yes' | 'failed'>('no');

  async function copy(command: string): Promise<void> {
    try {
      await navigator.clipboard.writeText(command);
      copied = 'yes';
    } catch {
      // The command stays on the screen, where a person selects it.
      [copied, whole] = ['failed', true];
    }
  }
</script>

<div class="setup">
  <div class="does">
    {#if setup.page != null}<ActionLink primary icon="carbon:login" href={setup.page} target="_blank" rel="noopener noreferrer">Open {provider.name}</ActionLink>{/if}
    {#if setup.command != null}<FormButton icon={copied === 'yes' ? 'carbon:checkmark' : 'carbon:copy'} tone={setup.page == null ? 'primary' : 'secondary'} onclick={() => void copy(setup.command ?? '')}>{copied === 'yes' ? 'Copied' : 'Copy command'}</FormButton>
      <FormButton icon="carbon:terminal" label={whole ? 'Hide the command' : 'Show the command'} tone="ghost" aria-expanded={whole} onclick={() => { whole = !whole; }} />{/if}
  </div>
  {#if copied === 'failed'}<p role="alert">Could not copy. Select the text and copy it.</p>{/if}
  {#if whole && setup.command != null}<code class="command" role="group" aria-label="Command">{setup.command}</code>{/if}
  <ol>{#each setup.steps as step (step)}<li>{step}</li>{/each}</ol>
  {#if setup.rights.length > 0}<ul aria-label="Rights">{#each setup.rights as right (right)}<li><Icon name="carbon:locked" size="sm" /><code>{right}</code></li>{/each}</ul>{/if}
</div>

<style>
  .setup {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: var(--space-3);
    color: var(--text-secondary);
    font-size: var(--text-sm);
    overflow-wrap: anywhere;
  }

  .does,
  ul {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2);
  }

  ol,
  ul,
  p {
    margin: 0;
  }

  ol {
    display: grid;
    gap: var(--space-2);
    padding: 0;
    list-style: none;
    counter-reset: step;
  }

  ol li {
    display: grid;
    grid-template-columns: auto minmax(0, 1fr);
    gap: var(--space-2);
    counter-increment: step;
  }

  ol li::before {
    content: counter(step);
    display: grid;
    place-items: center;
    inline-size: var(--space-6);
    block-size: var(--space-6);
    border-radius: var(--radius-pill);
    background: var(--accent-tint);
    color: var(--accent);
    font-weight: var(--weight-medium);
  }

  ul {
    padding: 0;
    list-style: none;
  }

  ul li {
    display: inline-flex;
    align-items: center;
    gap: var(--space-1);
    padding: var(--space-1) var(--space-2);
    border-radius: var(--radius-pill);
    background: var(--surface-base);
  }

  .command {
    padding: var(--space-3);
    border-radius: var(--radius-md);
    background: var(--surface-sunken);
    word-break: break-all;
    user-select: all;
  }

  [role='alert'] {
    color: var(--status-down);
  }
</style>
