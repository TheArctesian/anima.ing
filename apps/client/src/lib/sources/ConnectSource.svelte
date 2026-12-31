<script lang="ts">
  import type { Source } from './api';
  import ConnectDawarich from './dawarich/ConnectDawarich.svelte';
  import type { SourcesStore } from './store.svelte';
  import type { LinkOpening } from './connect/browser';
  import ConnectGithubDialog from './connect/ConnectGithubDialog.svelte';
  import GithubConnect from './connect/GithubConnect.svelte';

  interface Props {
    store: SourcesStore;
    source: Pick<Source, 'key' | 'name'>;
    opener?: (() => LinkOpening) | undefined;
    /** The click that led here opened the way to the browser, so the connection starts with no second one. */
    begun?: LinkOpening | undefined;
    /** Only a connection that waits for the person, or left an App at GitHub. */
    quiet?: boolean;
  }

  const { store, source, opener, begun, quiet = false }: Props = $props();
  let connecting = $state(false);
  const accounts = $derived(store.rows.filter((account) => account.sourceKey === source.key));
</script>

<!-- The way to connect one account of a source (SRC-003). -->
{#if source.key === 'github'}
  <!-- The operator makes the GitHub App in their own account; Anima.ing only keeps its key (PRJ-018). -->
  {#if !quiet}<p>Makes a GitHub App in your account; the hub keeps its key.</p>{/if}
  <GithubConnect {opener} {begun} {quiet} onKeyFile={() => { connecting = true; }} />
{:else if quiet}
  <!-- Nothing waits. -->
{:else if source.key === 'dawarich'}
  <ConnectDawarich {accounts} onConnect={(input) => store.connectDawarich(input)} />
{:else}
  <p>This version of the app cannot connect {source.name}. Update the app, or use <code>anima source connect</code>.</p>
{/if}

{#if connecting}
  <ConnectGithubDialog onConnect={(input) => store.connect(input)} onClose={() => { connecting = false; }} />
{/if}

<style>
  p {
    margin: 0;
    color: var(--text-secondary);
    font-size: var(--text-sm);
  }
</style>
