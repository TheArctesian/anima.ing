<script lang="ts">
  import { programName } from '$lib/agent-threads/thread';
  import FormButton from '$lib/forms/FormButton.svelte';
  import Modal from '$lib/forms/modal/Modal.svelte';
  import type { Bot } from '../api';
  import type { BotsState } from '../bots.svelte';
  import { HUB_LOAD_COPY, placeName, TERMS_COPY } from '../words';

  interface Props {
    bots: BotsState;
    bot: Bot;
    open: boolean;
    onClose: () => void;
  }

  const { bots, bot, open, onClose }: Props = $props();
  let hubLoad = $state(false);
  let busy = $state(false);
  let problem = $state<string | null>(null);
  const place = $derived(placeName(bot, bots.nodes));

  async function confirm(): Promise<void> {
    if (busy || (bot.hubLoadWarning && !hubLoad)) return;
    busy = true;
    problem = await bots.change(() => bots.api.confirm(bot.id, bot.revision, bot.hubLoadWarning && hubLoad));
    busy = false;
    if (problem === null) onClose();
  }
</script>

<!--
  The confirmation before the first run of this revision of the bot (THR-273): it names the bot, the program and the
  place, with the warning of the program; on a small hub also the warning of THR-290, which the person must tick.
-->
<Modal {open} title="Confirm the bot {bot.name}" {onClose} preset="md">
  <div class="terms">
    {#if bot.localModel}
      <p>Each trigger starts <strong>{bot.name}</strong> with {programName(bot.program)} and <strong>{bot.localModel}</strong> on <strong>{place}</strong>. Tools that require approval wait for you.</p>
    {:else}
      <p>The bot <strong>{bot.name}</strong> runs <strong>{programName(bot.program)}</strong> on <strong>{place}</strong> with full access, with no person at the machine, each time a trigger starts it.</p>
    {/if}
    <p class="copy">{TERMS_COPY[bot.program]}</p>
    {#if bot.hubLoadWarning}
      <label class="load">
        <input type="checkbox" bind:checked={hubLoad} />
        <span>{HUB_LOAD_COPY} I understand this.</span>
      </label>
    {/if}
    <p class="quiet">Each change of the bot asks for this confirmation again. The hub writes it in the audit log.</p>
    {#if problem !== null}<p class="problem" role="alert">{problem}</p>{/if}
  </div>
  {#snippet footer()}
    <FormButton data-autofocus onclick={onClose}>Not now</FormButton>
    <FormButton tone="primary" onclick={() => void confirm()} aria-disabled={busy || (bot.hubLoadWarning && !hubLoad)} aria-busy={busy}>Confirm</FormButton>
  {/snippet}
</Modal>

<style>
  .terms {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
  }

  p {
    margin: 0;
    line-height: var(--leading-normal);
  }

  strong {
    font-weight: var(--weight-medium);
  }

  .copy {
    padding: var(--space-3);
    border-inline-start: var(--border-focus) solid var(--status-warning);
    background: var(--surface-raised);
    font-size: var(--text-sm);
  }

  .load {
    display: flex;
    gap: var(--space-2);
    align-items: flex-start;
    font-size: var(--text-sm);
  }

  .load input {
    accent-color: var(--accent);
  }

  .quiet {
    color: var(--code-quiet-text);
    font-size: var(--text-sm);
  }

  .problem {
    color: var(--status-down-text);
    font-size: var(--text-sm);
  }
</style>
