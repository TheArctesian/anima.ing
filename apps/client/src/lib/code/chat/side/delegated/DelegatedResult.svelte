<script lang="ts">
  import { tick } from 'svelte';
  import FormButton from '$lib/forms/FormButton.svelte';
  import type { LiveThread } from '$lib/agent-threads/live/timeline';
  import type { LiveThreads } from '$lib/agent-threads/live/live.svelte';
  import { shownTitle } from '$lib/agent-threads/thread';
  import { addStoredQuote } from '../../../composer/context/draft-memory';
  import ReplyToParent from '../ReplyToParent.svelte';
  import { MAX_QUOTE_TITLE_CHARS, sameReply, type CompletedReply } from '../reply-context';

  interface Props {
    child: LiveThread;
    live: LiveThreads;
    quote: CompletedReply;
    resident: ReadonlyMap<string, CompletedReply>;
  }

  const { child, live, quote, resident }: Props = $props();
  const parent = $derived(child.row.delegatedFrom);
  const title = $derived(shownTitle(child.row));
  const eligible = $derived(live.linked === true && parent !== undefined
    && live.threads.has(parent) && live.listings.get(parent)?.removed !== true
    && title.length <= MAX_QUOTE_TITLE_CHARS && sameReply(quote, resident.get(quote.key)));
  let pending = $state.raw<{ child: string; parent: string; quote: CompletedReply }>();
  let problem = $state<string | null>(null);
  let said = $state('');
  let openerContainer = $state<HTMLDivElement>();
  const current = $derived(pending !== undefined && stillCurrent(pending));

  function stillCurrent(proof: NonNullable<typeof pending>): boolean {
    return eligible && child.row.id === proof.child && parent === proof.parent
      && live.threads.get(proof.child)?.row.delegatedFrom === proof.parent
      && sameReply(proof.quote, resident.get(proof.quote.key));
  }

  function open(): void {
    if (!eligible || parent === undefined) return;
    pending = { child: child.row.id, parent, quote };
    problem = null;
    said = '';
  }

  function close(): void {
    pending = undefined;
    problem = null;
    void tick().then(() => openerContainer?.querySelector('button')?.focus());
  }

  function add(): void {
    const proof = pending;
    if (proof === undefined || !stillCurrent(proof)) return;
    const result = addStoredQuote(proof.parent, {
      kind: 'quoted-turn', sourceThread: proof.child, sourceTitle: title,
      replyId: proof.quote.source, text: proof.quote.text,
    });
    if (result === 'full') {
      problem = 'This reply does not fit in the parent draft.';
    } else {
      said = result === 'added' ? 'Reply added to the parent draft.' : 'This reply is already in the parent draft.';
      close();
    }
  }
</script>

{#if pending !== undefined}
  <ReplyToParent {title} text={pending.quote.text} {current} {problem} onCancel={close} onConfirm={add} />
{:else if eligible}
  <div bind:this={openerContainer}>
    <FormButton size="sm" onclick={open}>Return result to parent</FormButton>
  </div>
{/if}
{#if said !== ''}<p role="status">{said}</p>{/if}
