<script lang="ts">
  import type { AppleStore } from '$lib/desktop/cloud/shell';
  import FormButton from '$lib/forms/FormButton.svelte';
  import SettingRow from '$lib/settings/SettingRow.svelte';
  import type { Answer } from '$lib/hosted/account';
  import { MANAGE_FAILED, RESTORE_FAILED, SUBSCRIBE_FAILED, endedText, offerText, paidText, type AppleSolo, type Ended } from './solo';

  interface Props {
    store: AppleStore;
    /** The plan of the hub may be another one now. */
    onchange: () => void;
  }

  const { store, onchange }: Props = $props();
  let solo = $state<AppleSolo | null>(null);
  let busy = $state<'subscribe' | 'restore' | 'manage' | null>(null);
  let message = $state('');
  let restoring = $state(false);
  let failed = $state(false);

  async function load(): Promise<void> {
    const answered = await store.solo();
    // With no answer there is nothing to sell and nothing to manage: the figures above say what is known.
    solo = answered.ok ? answered.value : null;
  }

  $effect(() => {
    void load();
  });

  function say(text: string, bad: boolean): void {
    [message, failed] = [text, bad];
  }

  async function run(what: 'subscribe' | 'restore', ask: () => Promise<Answer<Ended>>, failure: string): Promise<void> {
    if (busy !== null) return;
    busy = what;
    restoring = what === 'restore';
    say('', false);
    const ended = await ask();
    if (ended.ok) {
      say(endedText(ended.value), ended.value === 'other_account' || ended.value === 'card');
      await load();
      onchange();
    } else if (ended.problem !== 'cancelled') say(failure, true);
    busy = null;
  }

  async function manage(): Promise<void> {
    if (busy !== null) return;
    busy = 'manage';
    restoring = false;
    say('', false);
    const shown = await store.manage();
    busy = null;
    if (!shown.ok) say(MANAGE_FAILED, true);
    await load();
  }

  function reveal(node: HTMLElement): void {
    if (!node.isConnected) return;
    const active = document.activeElement;
    const focused = node.parentElement?.contains(active);
    if (!focused && (active !== document.body || node.getBoundingClientRect().top >= innerHeight)) return;
    node.scrollIntoView?.({ block: 'nearest', behavior: 'instant' });
  }

  function showResult(node: HTMLElement): void {
    // The outcome appears before the offer refresh finishes. Recheck its position
    // when the controls unlock, after wrapping or a font load may have moved it.
    const settled = busy === null;
    reveal(node);
    if (settled && document.fonts?.status === 'loading') void document.fonts.ready.then(() => reveal(node));
  }
</script>

{#snippet said()}{#if message !== ''}<p role={failed ? 'alert' : 'status'} {@attach showResult}>{message}</p>{/if}{/snippet}

<!-- The plan, its length, its price and its terms before the purchase, and a way to restore one (Guidelines 3.1.1 and 3.1.2). -->
{#if solo?.state === 'offer'}
  <SettingRow label="Solo">
    {#snippet hint()}
      {#if solo?.state === 'offer'}<p class="hint">{offerText(solo)}</p>{/if}
      <p class="hint">
        <a href="https://www.anima.ing/terms" target="_blank" rel="noopener noreferrer">Terms</a> ·
        <a href="https://www.anima.ing/privacy" target="_blank" rel="noopener noreferrer">Privacy policy</a>
      </p>
    {/snippet}
    <FormButton reflow tone="primary" aria-disabled={busy !== null} busy={busy === 'subscribe'} onclick={() => void run('subscribe', store.subscribe, SUBSCRIBE_FAILED)}>Subscribe</FormButton>
    {#snippet message()}{#if !restoring}{@render said()}{/if}{/snippet}
  </SettingRow>
  <SettingRow label="Already subscribed?">
    <FormButton reflow aria-disabled={busy !== null} busy={busy === 'restore'} onclick={() => void run('restore', store.restore, RESTORE_FAILED)}>Restore purchases</FormButton>
    {#snippet message()}{#if restoring}{@render said()}{/if}{/snippet}
  </SettingRow>
{:else if solo?.state === 'apple'}
  <SettingRow label="Solo">
    {#snippet hint()}{#if solo?.state === 'apple'}<p class="hint">{paidText(solo)}</p>{/if}{/snippet}
    <FormButton reflow busy={busy === 'manage'} onclick={() => void manage()}>Manage subscription</FormButton>
    {#snippet message()}{@render said()}{/snippet}
  </SettingRow>
{/if}

<style>
  p[role] {
    scroll-margin-block-end: calc(var(--phone-bar-block-size, 0px) + var(--space-2));
  }
</style>
