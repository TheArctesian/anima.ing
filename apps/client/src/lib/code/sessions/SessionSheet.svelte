<script lang="ts">
  import Markdown from '$lib/agent-threads/view/Markdown.svelte';
  import FormButton from '$lib/forms/FormButton.svelte';
  import ConfirmModal from '$lib/forms/modal/ConfirmModal.svelte';
  import Modal from '$lib/forms/modal/Modal.svelte';
  import { createConversation } from '../mobile/transcript.svelte';
  import type { SessionContent } from './api';
  import ResumeLocal from './ResumeLocal.svelte';
  import type { SessionsState } from './sessions.svelte';
  import { nodeName, programWords, readWords, sessionTitle } from './words';

  interface Props {
    sessions: SessionsState;
  }

  const { sessions }: Props = $props();
  let conversation = $state.raw(createConversation());
  let readState = $state<SessionContent['state'] | null>(null);
  let more = $state(false);
  let last = $state<string | null>(null);
  let problem = $state<string | null>(null);
  let busy = $state(false);
  let forgetting = $state(false);
  const session = $derived(sessions.session);
  const node = $derived(session === undefined ? '' : nodeName(session, sessions.nodes));
  const why = $derived(readState === null ? null : readWords(readState, node));

  async function read(id: string, after: string | null): Promise<void> {
    busy = true;
    const result = await sessions.api.content(id, after);
    busy = false;
    if (sessions.chosen !== id) return;
    if (!result.ok) {
      problem = result.error.message;
      return;
    }
    problem = result.value === null ? 'The hub has no reference with this ID.' : null;
    if (result.value === null) return;
    readState = result.value.state;
    more = result.value.more;
    // A node answers with the entries after `after`; one that it sent again is not drawn twice.
    const fresh = result.value.entries.filter((entry) => last === null || Number(entry.sequence) > Number(last));
    for (const entry of fresh) conversation.append(entry);
    last = fresh.at(-1)?.sequence ?? last;
  }

  // Each opened session reads its content from its node through the hub, which keeps none of it (THR-288).
  $effect(() => {
    const id = sessions.chosen;
    conversation = createConversation();
    readState = null;
    last = null;
    if (id !== null) void read(id, null);
  });
</script>

<!--
  The content of an imported session (THR-288): read from its node through the hub when the node is up. A node that is
  down, or that does not share its sessions, says so, and no content shows. The content is data from a computer: it is
  drawn as text.
-->
<Modal solid open={session !== undefined} title={session === undefined ? 'Session' : sessionTitle(session)} onClose={() => (sessions.chosen = null)} preset="lg" size="form">
  {#if session !== undefined}
    <p class="meta">{programWords(session.program)} on {node}{session.repository === null ? '' : ` · ${session.repository}`}</p>
    {#if !session.listed}<p class="meta">{node} no longer lists this session. The reference stays until you forget it.</p>{/if}
    {#if problem !== null}<p class="problem" role="alert">{problem}</p>{/if}
    {#if why !== null}
      <p class="state" role="status">{why}</p>
    {:else if readState === null && busy}
      <p class="meta" role="status">Reading the session from {node}…</p>
    {/if}
    <ol class="transcript" aria-label="Content of the session">
      <!-- A session of another computer is read only: its words, never the card of a bot draft (THR-295). -->
      {#each conversation.messages as message (message.sequence)}
        {#if message.role !== 'bot_draft'}
          <li class={message.role}>
            <span class="who">{message.role === 'you' ? 'You' : message.role === 'agent' ? programWords(session.program) : 'Note'}</span>
            <Markdown text={message.text} />
          </li>
        {/if}
      {/each}
    </ol>
    {#if more}<FormButton size="sm" tone="ghost" disabled={busy} onclick={() => read(session.id, last)}>Read more</FormButton>{/if}
    {#if session.listed && session.localModel}
      {#key JSON.stringify([session.id, session.localModel])}<ResumeLocal {session} api={sessions.api} />{/key}
    {/if}
  {/if}
  {#snippet footer()}
    <FormButton tone="ghost" onclick={() => (forgetting = true)}>Forget</FormButton>
    <FormButton tone="secondary" onclick={() => (sessions.chosen = null)}>Close</FormButton>
  {/snippet}
</Modal>
{#if session !== undefined}
  <ConfirmModal
    open={forgetting}
    title="Forget this session?"
    body="It leaves Code. The session on {node} does not change, and you can import it again."
    confirmLabel="Forget"
    onConfirm={async () => {
      const words = await sessions.forget(session.id);
      forgetting = words !== null;
      return words === null ? { ok: true, value: null } : { ok: false, error: { code: 'INTERNAL', message: words } };
    }}
    onCancel={() => (forgetting = false)}
  />
{/if}

<style>
  .meta {
    margin: 0;
    color: var(--code-quiet-text);
    font-size: var(--code-text-meta);
  }

  .state {
    margin: var(--space-3) 0;
    padding: var(--code-card-pad-block) var(--code-row-pad-inline);
    border-radius: var(--radius-md);
    background: var(--surface-raised);
    color: var(--status-warning-text);
  }

  .problem {
    margin: 0;
    color: var(--status-down-text);
    font-size: var(--text-sm);
  }

  .transcript {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
    margin: var(--space-3) 0;
    padding: 0;
    list-style: none;
  }

  .transcript li {
    display: grid;
    gap: var(--space-1);
    min-inline-size: 0;
    font-size: var(--code-text-body);
    overflow-wrap: anywhere;
  }

  .who {
    color: var(--code-quiet-text);
    font-size: var(--code-text-meta);
    font-weight: var(--weight-medium);
  }

  .notice {
    color: var(--code-quiet-text);
  }
</style>
