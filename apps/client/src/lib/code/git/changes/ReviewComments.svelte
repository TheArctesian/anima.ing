<script lang="ts">
  import { tick } from 'svelte';
  import type { ViewScope } from '$lib/agent-threads/workspace/changes';
  import type { CommentAnchor, ReviewAction, ReviewComment } from '$lib/agent-threads/workspace/comments';

  interface Props {
    scope: ViewScope;
    comments: readonly ReviewComment[];
    anchor: CommentAnchor | null;
    busy: boolean;
    onApply: (action: ReviewAction) => Promise<boolean>;
    onClose: (reason: 'added' | 'cancelled') => void;
  }
  const { scope, comments, anchor, busy, onApply, onClose }: Props = $props();

  let editor = $state<HTMLTextAreaElement>();
  let messageEditor = $state<HTMLTextAreaElement>();
  let priorAnchor: string | undefined;
  let body = $state('');
  let message = $state('');
  let sendId = $state<string>();
  const drafts = $derived(comments.filter((comment) => comment.round === null).map((comment) => comment.id));
  const waiting = $derived(comments.some((comment) => comment.state === 'queued' || comment.state === 'uncertain'));
  $effect(() => {
    if (anchor?.id !== priorAnchor) {
      priorAnchor = anchor?.id;
      body = '';
    }
    if (anchor !== null) editor?.focus();
  });
  const delivery = { queued: 'Queued', received: 'Received by the provider', uncertain: 'May have been sent', cancelled: 'Cancelled' };

  async function add(): Promise<void> {
    if (!anchor || busy || !body.trim()) return;
    const id = anchor.id;
    if (await onApply({ ...anchor, kind: 'add', scope, text: body })) {
      if (anchor?.id !== id) return;
      body = '';
      onClose('added');
      // Let the line editor unmount before deciding whether focus needs a new home.
      await tick();
      if (messageEditor?.isConnected && document.activeElement === document.body) messageEditor.focus();
    }
  }

  async function send(event: SubmitEvent): Promise<void> {
    event.preventDefault();
    if (busy) return;
    sendId ??= crypto.randomUUID();
    if (await onApply({ kind: 'send', id: sendId, scope, message, notes: drafts })) {
      message = '';
      sendId = undefined;
    } else {
      // A refusal banner can push the focused retry button below the dock.
      await tick();
      if (event.submitter && document.activeElement === event.submitter) event.submitter.scrollIntoView({ block: 'nearest' });
    }
  }
</script>

{#if anchor !== null || comments.length > 0}
  <section class="review" aria-label="Review comments" aria-busy={busy}>
    {#if anchor !== null}
      <form onsubmit={(event) => { event.preventDefault(); void add(); }}>
        <label>{anchor.path}, {anchor.side} line {anchor.line}
          <textarea bind:this={editor} bind:value={body} readonly={busy} aria-label="Line comment" maxlength={1024} rows={2}></textarea>
        </label>
        <div class="actions">
          <button type="submit" disabled={busy || body.trim() === ''}>Add comment</button>
          <button type="button" disabled={busy} onclick={() => { body = ''; onClose('cancelled'); }}>Cancel</button>
        </div>
      </form>
    {/if}
    {#each comments as comment (comment.id)}
      <div class="comment">
        <div>{comment.path}, {comment.side} line {comment.line ?? comment.original_line}
          {#if comment.line === null}<span class="status">Outdated</span>{/if}
          {#if comment.round !== null && comment.state !== null}<span class="status">Round {comment.round} · {delivery[comment.state]}</span>{/if}
        </div>
        <p>{comment.text}</p>
        {#if comment.round === null}
          <button type="button" disabled={busy} onclick={() => void onApply({ kind: 'remove', id: comment.id })}>Remove draft</button>
        {:else}
          <button type="button" disabled={busy} onclick={() => void onApply({ kind: 'set_handled', id: comment.id, handled: !comment.handled })}>{comment.handled ? 'Reopen comment' : 'Mark handled'}</button>
        {/if}
      </div>
    {/each}
    {#if waiting}<p class="status">Use Refresh diff for delivery updates.</p>{/if}
    {#if drafts.length > 0}
      <form onsubmit={send}>
        <label>Message with the review
          <textarea bind:this={messageEditor} bind:value={message} readonly={busy} aria-label="Message with the review" maxlength={2048} rows={2}></textarea>
        </label>
        <button type="submit" aria-disabled={busy}>Send review</button>
      </form>
    {/if}
  </section>
{/if}

<style>
  .review, form, .comment, label { display: grid; gap: var(--space-2); }
  .review { padding: var(--space-3); }
  form, .comment { padding-block: var(--space-2); border-block-end: var(--border-thin) solid var(--git-line); }
  form, label, textarea, .comment { min-inline-size: 0; overflow-wrap: anywhere; }
  .actions { display: flex; gap: var(--space-2); }
  .status { margin-inline-start: var(--space-2); color: var(--git-quiet); }
  p { margin: 0; white-space: pre-wrap; overflow-wrap: anywhere; }
  textarea, button {
    padding: var(--space-1) var(--space-2);
    background: var(--surface-raised);
    border: var(--border-thin) solid var(--git-line);
    border-radius: var(--radius-md);
    color: inherit;
    font: inherit;
  }
  button { justify-self: start; }
  button[aria-disabled='true'] { opacity: var(--opacity-disabled); }
  button:focus-visible, textarea:focus-visible { outline: var(--border-focus) solid var(--focus-ring); }
</style>
