<script lang="ts">
  import FormButton from '$lib/forms/FormButton.svelte';
  import type { HubResult } from '$lib/hub/hub';
  import type { Delivery, NotificationChannel } from '../api';
  import { failureText } from '../failure';
  import { NEVER_SENT, notificationLabel, outcomeWord, reasonOf, SENDING, shownTime, testOutcome } from './delivery';
  import { kindLabel, targetOf } from './target';

  interface Props {
    channel: NotificationChannel;
    /** NOT-004; the list records the delivery. */
    onSendTest: () => Promise<HubResult<Delivery>>;
    onEdit: () => void;
    onDelete: () => void;
  }

  const { channel, onSendTest, onEdit, onDelete }: Props = $props();
  const last = $derived(channel.lastDelivery);
  let testing = $state(false);
  /** A fixed sentence: the delivery's, or one for a refused call. */
  let outcome = $state('');

  async function sendTest(): Promise<void> {
    if (testing) return;
    testing = true;
    outcome = SENDING;
    const result = await onSendTest();
    testing = false;
    outcome = result.ok ? testOutcome(result.value) : failureText(result.error, 'test');
  }
</script>

<!-- A row as in Settings: the name and kind, one line of facts, quiet actions at the end (as the API keys rows). The facts
     stay a list of terms for a screen reader; on screen only "On by default" keeps its term. -->
<li aria-label={channel.name}>
  <div class="text">
    <div class="head">
      <strong>{channel.name}</strong>
      <span class="kind">{kindLabel(channel.kind)}</span>
    </div>
    <dl>
      <div><dt class="unseen">Target</dt><dd class="mono">{targetOf(channel.settings)}</dd></div>
      <div><dt>On by default</dt><dd>{channel.onByDefault ? 'Yes' : 'No'}</dd></div>
      <div class="last">
        <dt class="unseen">Last delivery</dt>
        {#if last === null}
          <dd class="when">{NEVER_SENT}</dd>
          <dd class="reason"></dd>
        {:else}
          <dd class="when">
            <time datetime={last.at}>{shownTime(last.at)}</time> · {notificationLabel(last.kind)} ·
            <span class="state" class:failed={!last.ok}>{outcomeWord(last)}</span>
          </dd>
          <dd class="reason">{reasonOf(last)}</dd>
        {/if}
      </div>
    </dl>
    <p class="outcome" role="status">{outcome}</p>
  </div>
  <div class="actions">
    <!-- The label stays while the hub works, so the buttons keep their width and focus (MOT-007). -->
    <FormButton tabindex={0} tone="ghost" aria-label="Send test through {channel.name}" aria-disabled={testing} aria-busy={testing} onclick={sendTest}>Send test</FormButton>
    <FormButton tabindex={0} tone="ghost" aria-label="Edit {channel.name}" data-edit={channel.id} onclick={onEdit}>Edit</FormButton>
    <span class="delete"><FormButton tabindex={0} tone="ghost" aria-label="Delete {channel.name}" data-delete={channel.id} onclick={onDelete}>Delete</FormButton></span>
  </div>
</li>

<style>
  li {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto;
    align-items: center;
    gap: var(--space-2) var(--space-6);
    padding: var(--space-3) var(--space-1);
    border-block-start: var(--border-thin) solid var(--border-subtle);
  }

  .text {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
    min-inline-size: 0;
  }

  .head {
    display: flex;
    align-items: baseline;
    gap: var(--space-2);
  }

  strong {
    min-inline-size: 0;
    font-weight: var(--weight-medium);
    overflow-wrap: anywhere;
  }

  .kind {
    color: var(--text-secondary);
    font-size: var(--text-sm);
  }

  /* One line of facts with a dot between them; the failure reason follows its word. */
  dl {
    display: flex;
    flex-wrap: wrap;
    gap: 0 var(--space-2);
    margin: 0;
    color: var(--text-secondary);
    font-size: var(--text-sm);
    line-height: var(--leading-normal);
  }

  dl > div {
    display: flex;
    flex-wrap: wrap;
    gap: 0 var(--space-1);
    min-inline-size: 0;
  }

  dl > div + div::before {
    content: '·' / '';
  }

  /* The last delivery always has its own line, so no line starts with a dot. */
  dl > .last {
    flex-basis: 100%;
  }

  dl > .last::before {
    content: none;
  }

  dt,
  dd {
    margin: 0;
    overflow-wrap: anywhere;
  }

  .unseen {
    position: absolute;
    inline-size: var(--border-thin);
    block-size: var(--border-thin);
    overflow: hidden;
    clip-path: inset(50%);
    white-space: nowrap;
  }

  .mono {
    font-family: var(--font-mono);
  }

  .reason:not(:empty)::before {
    content: '—' / '';
    margin-inline-end: var(--space-1);
  }

  /* A failure is the word and a bar beside it, never colour alone (UI-003). */
  .failed {
    padding-inline-start: var(--space-1);
    border-inline-start: var(--border-focus) solid var(--status-down);
    color: var(--text);
    font-weight: var(--weight-medium);
  }

  /* What Send test came to: shown under the facts once a test ran. */
  .outcome {
    margin: 0;
    color: var(--text-secondary);
    font-size: var(--text-sm);
    line-height: var(--leading-normal);
  }

  .outcome:empty {
    display: none;
  }

  .actions {
    display: flex;
    flex-wrap: wrap;
    justify-content: end;
    gap: var(--space-1);
  }

  /* Delete is quiet too; its word in the danger colour says what it does. */
  .delete > :global(button) {
    color: var(--status-down-text);
  }

  @container (max-inline-size: 16rem) {
    .head {
      flex-direction: column;
      align-items: stretch;
      gap: var(--space-1);
    }
  }

  @container (max-inline-size: 32rem) {
    li {
      grid-template-columns: minmax(0, 1fr);
    }

    .actions {
      justify-content: start;
    }
  }
</style>
