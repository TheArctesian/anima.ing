<script lang="ts">
  import { untrack } from 'svelte';
  import FormButton from '$lib/forms/FormButton.svelte';
  import type { Connection, HubResult } from '$lib/hub/hub';
  import type { CommandReceipt, RemoteCodeApi, ThreadSummary } from './api';
  import CommandStatus from './remote/CommandStatus.svelte';
  import { choiceAnswer, stillOffered, type ChoiceAnswer } from './remote/choice';
  import { followReceipt, watchRemote } from './remote/receipt.svelte';
  import type { RecoveryScope } from './remote/recovery';
  import { commandWaiting } from './remote/status';

  interface Props {
    thread: string;
    question: NonNullable<ThreadSummary['question']>;
    remote: RemoteCodeApi;
    /** `null` while no person is signed in: the row shows the question and no buttons. */
    scope: RecoveryScope | null;
    connection: Connection;
    onanswered: () => void;
  }

  const { thread, question, remote, scope, connection, onanswered }: Props = $props();
  /** The same receipt slot as the thread view, so either one finds an answer that the other sent (R-429). */
  const answer = untrack(() => scope === null ? null : followReceipt(
    (id) => remote.command(id), { waiting: commandWaiting }, { scope, key: scope.key(['answer', thread]) },
  ));
  let sent: ChoiceAnswer | null = null;
  let offline = $state(typeof navigator !== 'undefined' && navigator.onLine === false);
  const ready = $derived(answer !== null && !offline && connection === 'connected' && !answer.blocked);

  $effect(() => {
    if (answer === null || offline) return;
    untrack(() => { void answer.refresh(); });
    return watchRemote(() => { void answer.refresh(); });
  });

  $effect(() => {
    if (answer?.receipt?.state === 'recorded') untrack(onanswered);
  });

  const refused = (message: string): HubResult<CommandReceipt> => ({ ok: false, error: { code: 'FORBIDDEN', message } });

  /** Reads the live offer, then sends the choice through `answerAgentThreadRequest`; a retry sends the same answer. */
  async function send(label: string, command: string, reentry: boolean): Promise<HubResult<CommandReceipt>> {
    const offer = await remote.control(thread);
    if (!offer.ok) return offer;
    if (reentry && sent !== null) {
      return stillOffered(offer.value, sent) ? remote.answer({ ...sent, thread, command }) : refused('The computer no longer offers this action.');
    }
    const chosen = choiceAnswer(offer.value, question.request, label);
    if (!chosen.ok) return refused(chosen.reason);
    sent = chosen.value;
    return remote.answer({ ...chosen.value, thread, command });
  }

  function choose(label: string): void {
    if (answer === null || !ready) return;
    void answer.start((command, reentry) => send(label, command, reentry));
  }
</script>

<svelte:window ononline={() => { offline = false; }} onoffline={() => { offline = true; }} />

<div class="question">
  <p>{question.text}</p>
  {#if answer !== null && question.choices.length > 0}
    <div class="choices">
      {#each question.choices as label, at (label)}
        <FormButton size="md" tone={at === question.choices.length - 1 ? 'primary' : 'secondary'} disabled={!ready} onclick={() => { choose(label); }}>{label}</FormButton>
      {/each}
    </div>
    {#if offline}
      <p role="status">{answer.pending ? 'Reconnect to check your answer.' : 'Reconnect to answer.'}</p>
    {/if}
    <CommandStatus action={answer} label="Answer" offered={!offline} {offline} />
  {/if}
</div>

<style>
  .question {
    container: question / inline-size;
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: var(--space-2);
    min-inline-size: 0;
    padding-block-end: var(--space-3);
    padding-inline-start: clamp(0px, 100% - 16rem, var(--control-sm) + var(--space-3));
  }

  p {
    margin: 0;
    color: var(--text-secondary);
    font-size: var(--text-md);
  }

  .choices {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2);
  }

  /* Leave separate touch targets when a long choice wraps onto a second row. */
  .question :global(button) {
    min-block-size: var(--target-min-touch);
    block-size: auto;
    max-inline-size: 100%;
    padding: var(--space-1) var(--space-2);
    white-space: normal;
    overflow-wrap: anywhere;
  }

  .question :global(p) { overflow-wrap: anywhere; }

  @container question (inline-size < 18rem) {
    .choices :global(button) { inline-size: 100%; }
  }

  .question :global(p[role='status']) {
    margin: 0;
    color: var(--text-secondary);
    font-size: var(--text-xs);
  }
</style>
