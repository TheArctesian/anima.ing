<script lang="ts">
  import type { ViewScope } from '$lib/agent-threads/workspace/changes';
  import type { CommentAnchor, ReviewAction, ReviewComment } from '$lib/agent-threads/workspace/comments';

  interface Props {
    scope: ViewScope;
    comments: readonly ReviewComment[];
    anchor: CommentAnchor | null;
    busy: boolean;
    onApply: (action: ReviewAction) => Promise<boolean>;
    onClose: () => void;
  }
  const { scope, comments, anchor, busy, onApply, onClose }: Props = $props();

  let editor = $state<HTMLTextAreaElement>();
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
    if (anchor === null) return;
    if (await onApply({ ...anchor, kind: 'add', scope, text: body })) {
      body = '';
      onClose();
    }
  }

  async function send(): Promise<void> {
    sendId ??= crypto.randomUUID();
    if (await onApply({ kind: 'send', id: sendId, scope, message, notes: drafts })) {
      message = '';
      sendId = undefined;
    }
  }
</script>

{#if anchor !== null || comments.length > 0}
  <section class="review" aria-label="Review comments">
    {#if anchor !== null}
      <form onsubmit={(event) => { event.preventDefault(); void add(); }}>
        <label>{anchor.path}, {anchor.side} line {anchor.line}
          <textarea bind:this={editor} bind:value={body} aria-label="Line comment" maxlength={1024} rows={2}></textarea>
        </label>
        <div class="actions">
          <button type="submit" disabled={busy || body.trim() === ''}>Add comment</button>
          <button type="button" onclick={() => { body = ''; onClose(); }}>Cancel</button>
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
      <form onsubmit={(event) => { event.preventDefault(); void send(); }}>
        <label>Message with the review
          <textarea bind:value={message} aria-label="Message with the review" maxlength={2048} rows={2}></textarea>
        </label>
        <button type="submit" disabled={busy}>Send review</button>
      </form>
    {/if}
  </section>
{/if}

<style>
  .review, form, .comment, label { display: grid; gap: var(--space-2); }
  .review { padding: var(--space-3); }
  form, .comment { padding-block: var(--space-2); border-block-end: var(--border-thin) solid var(--git-line); }
  .comment { min-inline-size: 0; overflow-wrap: anywhere; }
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
  button:focus-visible, textarea:focus-visible { outline: var(--border-focus) solid var(--focus-ring); }
</style>
