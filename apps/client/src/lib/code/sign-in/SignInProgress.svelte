<script lang="ts">
  import { programName } from '$lib/agent-threads/thread';
  import type { LocalSignIn } from './local-sign-in.svelte';
  import FormButton from '$lib/forms/FormButton.svelte';
  import { linkOpening, type LinkOpening } from '$lib/sources/connect/browser';
  import CodeToEnter from '../bots/runner/own/CodeToEnter.svelte';
  import { writeNow } from '../bots/runner/own/visit';
  import { vendorOf, wordsOf } from './ways';

  interface Props {
    flow: LocalSignIn;
    /** In a panel of its own colour; without it the caller has a frame. */
    panel?: boolean;
    opener?: (() => LinkOpening) | undefined;
  }

  const { flow, panel = false, opener = linkOpening }: Props = $props();
  const now = $derived(flow.now);
  const vendor = $derived(now === null ? '' : vendorOf(now));
  const words = $derived(now === null ? (flow.open ? 'Starting the sign-in…' : '') : wordsOf(now));
  const bad = $derived(now?.phase === 'refused' || now?.phase === 'failed' || now?.phase === 'no_models');

  /** The code goes along when it is not on the clipboard yet. */
  async function openPage(page: string, code: string | null): Promise<void> {
    const opening = opener();
    if (code !== null && flow.arrival?.copied === false && (await writeNow(code))) flow.copied();
    await opening.open(page);
  }
</script>

<!-- The sign-in of a program of this computer at the page of its vendor (THR-358). -->
{#if flow.open}
  <div class="now" class:panel>
    {#if now?.phase === 'waiting'}
      {@const { code } = now}
      {#if code !== null}
        <CodeToEnter {code} {vendor} copied={flow.arrival?.copied === true} oncopied={() => { flow.copied(); }} />
      {/if}
      <p>{code === null ? `Approve it at ${vendor}. ` : ''}Check that the page is from {vendor} and names {programName(now.program)}.</p>
    {/if}
    <p role="status">{words}</p>
    <div class="acts">
      {#if now?.phase === 'waiting' && flow.arrival !== null}
        {@const { page, code } = now}
        <FormButton size="sm" tone={flow.arrival.opened ? 'secondary' : 'primary'} onclick={() => void openPage(page, code)}>{flow.arrival.opened ? 'Open the page again' : `Open the ${vendor} page`}</FormButton>
      {/if}
      {#if now?.phase !== 'checking'}<FormButton tone="ghost" size="sm" onclick={() => void flow.cancel()}>Cancel sign-in</FormButton>{/if}
    </div>
  </div>
{:else}
  <p role="status" class:bad>{words}</p>
  {#if flow.problem !== null}<p class="bad" role="alert">{flow.problem}</p>{/if}
{/if}

<style>
  .now {
    display: grid;
    gap: var(--space-3);
  }

  .panel {
    padding: var(--space-5);
    border-radius: var(--radius-panel);
    background: var(--accent-tint);
  }

  .acts {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2);
  }

  p {
    margin: 0;
    color: var(--text-secondary);
    font-size: var(--text-sm);
  }

  p:empty {
    display: none;
  }

  .bad {
    color: var(--status-down-text);
  }
</style>
