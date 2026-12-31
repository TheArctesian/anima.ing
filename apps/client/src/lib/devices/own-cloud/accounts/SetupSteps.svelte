<script lang="ts">
  import FormButton from '$lib/forms/FormButton.svelte';
  import CopyText from '$lib/forms/copy/CopyText.svelte';
  import type { Provider, Setup } from '../api';

  interface Props {
    provider: Provider;
    /** The way to the credentials in the chosen region of the provider (CVM-036). */
    setup: Setup;
  }

  const { provider, setup }: Props = $props();
  /** A person can read all of the command before it runs in their account. */
  let whole = $state(false);
</script>

<div class="setup">
  <!-- eslint-disable-next-line svelte/no-navigation-without-resolve -- a page of the provider, not a route of this app -->
  {#if setup.page != null}<a href={setup.page} target="_blank" rel="noopener noreferrer">Open {provider.name}</a>{/if}
  <ol>{#each setup.steps as step (step)}<li>{step}</li>{/each}</ol>
  {#if setup.rights.length > 0}<p>Rights: {#each setup.rights as right, index (right)}{index === 0 ? '' : ', '}<code>{right}</code>{/each}</p>{/if}
  {#if setup.command != null}
    <CopyText label="Command" text={setup.command} shown={whole ? setup.command : `${setup.command.slice(0, 64)}…`} buttonLabel="Copy command" />
    <div class="whole"><FormButton size="sm" reflow aria-expanded={whole} onclick={() => { whole = !whole; }}>{whole ? 'Shorten command' : 'Show whole command'}</FormButton></div>
  {/if}
</div>

<style>
  .setup {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: var(--space-2);
    color: var(--text-secondary);
    font-size: var(--text-sm);
    overflow-wrap: anywhere;
  }

  ol,
  p {
    margin: 0;
  }

  ol {
    padding-inline-start: var(--space-4);
  }

  a {
    justify-self: start;
    color: var(--accent);
    text-underline-offset: var(--space-1);
  }
</style>
