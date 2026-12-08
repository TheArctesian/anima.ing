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
  const ready = $derived(answer !== null && connection === 'connected' && !answer.blocked);

  $effect(() => {
    if (answer === null) return;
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

<div class="question">
  <p>{question.text}</p>
  {#if answer !== null && question.choices.length > 0}
    <div class="choices">
      {#each question.choices as label, at (label)}
        <FormButton size="md" tone={at === question.choices.length - 1 ? 'primary' : 'secondary'} disabled={!ready} onclick={() => { choose(label); }}>{label}</FormButton>
      {/each}
    </div>
    <CommandStatus action={answer} label="Answer" offered />
  {/if}
</div>

<style>
  .question {
    display: grid;
    gap: var(--space-2);
    min-inline-size: 0;
    padding-block-end: var(--space-3);
    padding-inline-start: calc(var(--control-sm) + var(--space-3));
  }

  p {
    margin: 0;
    color: var(--text-secondary);
    font-size: var(--text-md);
    overflow-wrap: anywhere;
  }

  .choices {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2);
  }

  /* A button 32 px high keeps the touch target of 44 px (mockup code-bots, version 6). */
  .choices :global(button) { position: relative; }

  .choices :global(button)::after {
    position: absolute;
    inset: calc((var(--target-min-touch) - var(--control-md)) / -2) 0;
    content: '';
  }

  .question :global(p[role='status']) {
    margin: 0;
    color: var(--text-secondary);
    font-size: var(--text-xs);
  }
</style>
