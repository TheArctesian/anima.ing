<script lang="ts">
  import { tick } from 'svelte';
  import { resolve } from '$app/paths';
  import CodeIcon from '../../../icons/CodeIcon.svelte';
  import Review from '../context/Review.svelte';
  import { HISTORY_FULL, type PlainConversation } from '../chat.svelte';
  import { cloudModel } from '../cloud';
  import Fold from '../view/Fold.svelte';

  const { chat, temporary, focusMessage }: { chat: PlainConversation; temporary: boolean; focusMessage: () => void } = $props();
  let notices = $state<HTMLDivElement>();
  let retry = $state<HTMLButtonElement>();
  const plans = $derived([...new Set(chat.models.flatMap((id) => cloudModel(id)?.plan ?? []))]);
  const unavailable = $derived(!chat.listing && (chat.models.length === 0 || chat.listProblem !== ''));

  /** Refresh removes its own trigger. Return keyboard users to a useful action unless they moved on. */
  async function refresh(event: MouseEvent): Promise<void> {
    const keyboard = event.detail === 0 && document.activeElement === event.currentTarget;
    await chat.loadModels();
    if (!keyboard) return;
    await tick();
    if (!notices?.isConnected || document.activeElement !== document.body) return;
    if (retry) retry.focus();
    else focusMessage();
  }
</script>

<!-- What stands in the way of a message, beside the composer. With nothing to say it takes no room. -->
<div class="notices" bind:this={notices}>
  {#if unavailable}
    <div class="missing">
      <div class="line">
        <CodeIcon name={chat.listProblem === '' ? 'info' : 'triangle-alert'} />
        {#if chat.listProblem !== ''}<p role="alert">{chat.listProblem}</p>
        {:else}<p>No chat models are available on this computer.</p>{/if}
        <button type="button" disabled={chat.pending !== null || chat.cancelling} bind:this={retry} onclick={refresh}><CodeIcon name="refresh-cw" />Refresh models</button>
      </div>
      <div class="setup">
        <Fold label="Connect a local model">
          {#if plans.length}<p>You can also choose a cloud model in the model menu. It uses your {plans.join(' or ')} plan.</p>{/if}
          <p>Chat registers this computer once for all validated models. Check that it is enrolled on this hub and has a validated copy in <a href={resolve('/hosting/models')}>Hosting → Models</a>, then refresh models. To intentionally replace previous access, find this computer with <code>anima devices list</code> and run <code>anima model address register --device &lt;device-id&gt;</code> on the same hub.</p>
        </Fold>
      </div>
    </div>
  {:else if chat.listing && chat.models.length === 0}
    <p role="status">Loading local models…</p>
  {/if}
  {#if chat.storageIssue === 'changed'}<p class="error" role="alert">This chat changed in another window. Reload to get its saved history.</p>
  {:else if chat.storageIssue === 'unreadable'}<p class="error" role="alert">The saved chat could not be read. Clear chat to start over.</p>
  {:else if chat.storageIssue === 'unavailable'}<p class="error" role="alert">Chat could not save your latest changes on this computer.</p>
  {:else if temporary}<p>This chat is temporary because the signed-in account could not be verified.</p>{/if}
  <Review {chat} />
  {#if chat.draftTooLong}<p class="error" role="alert">This message is too long to send or save. Shorten it to continue.</p>
  {:else if chat.messageProblem !== ''}<p class="error" role="alert">{chat.messageProblem}</p>
  {:else if chat.historyFull}<p role="status">{HISTORY_FULL}</p>{/if}
  {#if chat.cancelling}<p role="status">Stopping reply…</p>{/if}
</div>

<style>
  .notices {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    color: var(--code-quiet-text);
    font-size: var(--code-text-small);
    overflow-wrap: anywhere;
  }

  .notices:not(:has(> *)) { display: none; }

  .missing {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
    padding-inline: var(--code-composer-pad-inline) var(--code-composer-footer-pad);
  }

  .line {
    display: flex;
    gap: var(--space-2);
    align-items: center;
  }

  .line p {
    flex: 1;
    min-inline-size: 0;
  }

  .line > :global(.code-icon) { flex: none; }
  .line:has([role='alert']) > :global(.code-icon) { color: var(--status-down-text); }

  /* Under the words of the line, not under its icon. */
  .setup { padding-inline-start: calc(var(--code-icon) + var(--space-2)); }

  button {
    display: inline-flex;
    flex: none;
    gap: var(--space-2);
    align-items: center;
    block-size: var(--code-control-dense);
    padding: 0 var(--space-2);
    border: 0;
    border-radius: var(--radius-md);
    background: none;
    color: var(--text);
    font: inherit;
    font-weight: var(--weight-medium);
    cursor: pointer;
  }

  button:hover:not(:disabled) { background: var(--surface-hover); }
  button:disabled { opacity: var(--opacity-disabled); }

  button:focus-visible {
    outline: var(--border-focus) solid var(--focus-ring);
    outline-offset: calc(var(--border-focus) * -1);
  }

  @media (any-pointer: coarse), (width < 40rem) {
    button { min-block-size: var(--target-min-touch); }
  }

  @media (width < 30rem) {
    .line { display: grid; grid-template-columns: auto minmax(0, 1fr); align-items: baseline; }
    .line button { grid-column: 2; justify-self: start; margin-inline-start: calc(-1 * var(--space-2)); }
  }

  a { color: var(--accent); }
  p { margin: 0; }
  .setup p { margin-block-start: var(--space-1); }
  .error { color: var(--status-down-text); }
</style>
