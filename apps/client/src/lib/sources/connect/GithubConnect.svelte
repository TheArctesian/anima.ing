<script lang="ts">
  import { untrack } from 'svelte';
  import ActionLink from '$lib/forms/ActionLink.svelte';
  import FormButton from '$lib/forms/FormButton.svelte';
  import { useHub } from '$lib/hub/context';
  import { describeAttempt, hubPageAddress, NO_ATTEMPT, NO_BROWSER_ADDRESS, RESTARTED, signInLine, TAB_BLOCKED } from './attempt';
  import { githubConnectApi } from './api';
  import { linkOpening, type LinkOpening } from './browser';
  import { GithubConnectStore } from './github-connect.svelte';

  interface Props {
    /** It is called inside the click. */
    opener?: (() => LinkOpening) | undefined;
    /** Made in the click that led here: the connection starts as soon as the hub says that it can. */
    begun?: LinkOpening | undefined;
    /** Shows only a connection that waits for the person, or left an App at GitHub. */
    quiet?: boolean;
    onKeyFile: () => void;
  }

  const { opener = linkOpening, begun, quiet = false, onKeyFile }: Props = $props();
  // The hub is fixed for the life of the row.
  const hub = untrack(() => useHub());
  const store = new GithubConnectStore(githubConnectApi(hub));
  /** Until the hub says the browser flow can start, no one-time link is asked for (K-E1 Section 7a). */
  const canBrowse = $derived(typeof store.browserPage === 'string');
  const noBrowserAddress = $derived(store.browserPage === null);
  const signIn = $derived(typeof store.browserPage === 'string' ? signInLine(store.browserPage) : '');
  const view = $derived(store.attempt !== null ? describeAttempt(store.attempt) : store.restarted ? RESTARTED : NO_ATTEMPT);
  const pageUrl = $derived(store.blocked && store.attempt !== null ? hubPageAddress(store.attempt.pageUrl) : null);

  const waits = $derived(view.cancel || view.continueInBrowser || view.installUrl !== null || view.appSettingsUrl !== null || store.refusal !== '');
  let started = false;

  $effect(() => {
    // The read looks at the attempt that it changes: tracked, it would start itself again without end.
    void untrack(() => store.ensureLoaded()).then(startBegun);
    return () => {
      store.stop();
      if (!started) begun?.close();
      started = true;
    };
  });

  /** The first click carries on where it can; else its empty tab closes, and the line says why. */
  async function startBegun(): Promise<void> {
    if (begun === undefined || started) return;
    started = true;
    if (!canBrowse) begun.close();
    else if (view.continueInBrowser) await store.continueInBrowser(begun);
    else if (view.start) await store.start(begun);
    else begun.close();
  }

  function openOnGithub(url: string): void {
    const opening = opener();
    void opening.open(url);
  }
</script>

{#if !quiet || waits}
<div class="connect">
  {#if noBrowserAddress}
    <p class="line" role="status">{NO_BROWSER_ADDRESS}</p>
  {:else if view.line !== ''}
    <p class="line" role="status">{view.line}</p>
  {/if}
  {#if canBrowse && signIn !== '' && (view.start || view.continueInBrowser)}
    <p class="line">{signIn}</p>
  {/if}
  {#if store.attempt?.phase === 'AT_GITHUB' && canBrowse}
    <details>
      <summary>Having trouble?</summary>
      <p class="line">If the name is taken, choose another and try again. GitHub may ask for your password.</p>
    </details>
  {/if}
  {#if pageUrl !== null && canBrowse}
    <p class="line">{TAB_BLOCKED}</p>
  {/if}
  {#if store.refusal !== ''}
    <p class="line" role="alert">{store.refusal}</p>
  {/if}
  <div class="actions">
    {#if pageUrl !== null && canBrowse}
      <ActionLink primary icon="carbon:launch" href={pageUrl} target="_blank" rel="noopener noreferrer">Open connect page</ActionLink>
    {/if}
    {#if view.start && canBrowse}
      <FormButton tone="primary" busy={store.busy} onclick={() => void store.start(opener())}>Connect GitHub</FormButton>
    {/if}
    {#if view.installUrl !== null && canBrowse}
      {@const url = view.installUrl}
      <FormButton tone="primary" onclick={() => { openOnGithub(url); }}>Install on GitHub</FormButton>
    {/if}
    {#if view.continueInBrowser && canBrowse}
      <FormButton tone="primary" icon="carbon:launch" busy={store.busy} onclick={() => void store.continueInBrowser(opener())}>Continue in browser</FormButton>
    {/if}
    {#if view.appSettingsUrl !== null}
      {@const url = view.appSettingsUrl}
      <FormButton onclick={() => { openOnGithub(url); }}>Delete App on GitHub</FormButton>
    {/if}
    {#if view.cancel}
      <FormButton tone="ghost" onclick={() => void store.cancel()}>Cancel</FormButton>
    {/if}
    <span class="alternate"><FormButton tone="ghost" icon="carbon:password" onclick={onKeyFile}>Use key file</FormButton></span>
  </div>
</div>
{/if}

<style>
  .connect {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
  }

  .connect:not(:first-child) {
    margin-block-start: var(--space-3);
  }

  .line[role='status'] {
    color: var(--text);
    font-weight: var(--weight-medium);
    font-size: inherit;
  }

  summary {
    cursor: pointer;
    color: var(--text-secondary);
    font-size: var(--text-sm);
  }

  details[open] summary {
    margin-block-end: var(--space-2);
  }

  .alternate {
    margin-inline-start: auto;
  }

  .actions {
    align-items: center;
    margin-block-start: var(--space-2);
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2);
  }

  .line {
    margin: 0;
    color: var(--text-secondary);
    font-size: var(--text-sm);
    overflow-wrap: anywhere;
  }
</style>
