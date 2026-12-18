<script lang="ts">
  import { onMount, tick, untrack } from 'svelte';
  import FormButton from '$lib/forms/FormButton.svelte';
  import Modal from '$lib/forms/modal/Modal.svelte';
  import { localPicker } from '../local.svelte';
  import { CAN, cannot } from '../../composer/draft';
  import ModelPicker from '../../composer/picker/ModelPicker.svelte';
  import Editor from '../../composer/editor/Editor.svelte';
  import Files from './files/Files.svelte';
  import Review from './context/Review.svelte';
  import Settings from './settings/Settings.svelte';
  import Reply from './Reply.svelte';
  import type { Discover } from './native';
  import type { Turn } from './record';
  import { HISTORY_FULL, PlainConversation } from './chat.svelte';

  const { origin, key, selection, discover, onsaved }: { onsaved?: (draft: string, turns: readonly Turn[]) => void; selection?: { model: string } | undefined; discover?: Discover; origin: string; key: string | null } = $props();
  const chat = untrack(() => new PlainConversation(origin, key, discover));
  const desktop = localPicker();
  let revision = desktop?.revision;
  $effect(() => {
    if (desktop && revision !== desktop.revision && !chat.listing && !chat.pending && !chat.cancelling) {
      revision = desktop.revision;
      untrack(() => { void chat.loadModels(); });
    }
  });
  let scroller = $state<HTMLElement>();
  let following = true;
  let clearing = $state(false);
  let clearFailed = $state(false);
  let editor: Editor | undefined = $state();
  let draftReady = $state(false);
  const savedDraft = $derived(chat.pending?.prompt ?? chat.draft);

  onMount(() => {
    chat.restore();
    draftReady = true;

    return () => chat.close();
  });

  $effect(() => {
    const requested = selection?.model;
    untrack(() => { void chat.loadModels(requested); });
  });

  function stayAtEnd(): void {
    const lane = scroller;
    if (lane !== undefined && following) void tick().then(() => {
      if (lane.isConnected && following) lane.scrollTop = lane.scrollHeight;
    });
  }

  $effect(() => {
    if (chat.pending !== null || chat.turns.length > 0) stayAtEnd();
  });

  $effect(() => {
    if (!draftReady) return;
    chat.save(savedDraft, chat.turns);
    if (!chat.storageIssue && !chat.draftTooLong) untrack(() => onsaved?.(savedDraft, chat.turns));
  });

  export function canLeave(): boolean {
    return draftReady && !chat.files.reading && !chat.files.items.length && !chat.pending && !chat.cancelling && !chat.draftTooLong
      && (!chat.storageIssue || (chat.storageIssue === 'unreadable' && !chat.draft));
  }

  export function removeSaved(): boolean {
    return chat.clear();
  }

  function scroll(event: Event & { currentTarget: HTMLElement }): void {
    const lane = event.currentTarget;
    following = lane.scrollHeight - lane.scrollTop - lane.clientHeight <= 56;
  }

  function ask(): void {
    if (chat.canSend) following = true;
    void chat.ask();
  }

  function keyboard(event: KeyboardEvent): boolean {
    if (event.key !== 'Enter' || !(event.metaKey || event.ctrlKey)) return false;
    ask();
    return true;
  }

  function clear(): void {
    if (!chat.clear()) {
      clearFailed = true;
      return;
    }
    clearing = false;
    following = true;
    void tick().then(() => editor?.focus());
  }
</script>

{#snippet exchange(turn: Turn, streaming = false)}
  {@const { model, prompt, answer } = turn}
  {@const stats = chat.stats.get(turn.id)}
  <p class="user"><span class="sr-only">You: </span>{prompt}</p>
  <article class="answer" aria-label={'Reply from ' + model}>
    <p class="model-name">{model}</p>
    {#if answer !== ''}<Reply text={answer} {streaming} />{/if}
    {#if stats}
      <details class="quiet">
        <summary>{stats.timing}</summary>
        <p>{stats.details}</p>
      </details>
    {/if}
  </article>
{/snippet}

<section class="chat" aria-label="Chat">
  <div class="scroller" bind:this={scroller} onscroll={scroll}>
    <div class="lane">
      {#each chat.turns as turn (turn.id)}{@render exchange(turn)}{/each}
      {#if chat.pending !== null}
        {@render exchange(chat.pending, true)}
        <p class="quiet" role="status">{chat.progress}</p>
      {:else if chat.turns.length === 0 && chat.models.length !== 0}
        <h2>Start a chat</h2>
      {/if}
    </div>
  </div>

  <form class="composer" aria-label="Chat composer" onsubmit={(event) => { event.preventDefault(); ask(); }}>
    <div class="catalog">
      <ModelPicker chatOnly catalogue={chat.catalogue}
        value={{ provider: 'local', model: chat.model, effort: null, speed: null, toggles: [], mode: '' }}
        can={chat.pending || chat.cancelling ? cannot('Wait for the reply to finish.') : CAN}
        onChange={(next) => { chat.selectModel(next.model); }}
        onAsk={() => { void chat.loadModels(); }} />
      <FormButton size="sm" disabled={chat.listing || chat.pending !== null || chat.cancelling} onclick={() => { void chat.loadModels(); }}>Refresh models</FormButton>
      <div class="clear">
        <FormButton size="sm" tone="ghost" disabled={chat.pending !== null || chat.cancelling || (chat.turns.length === 0 && !chat.customized && !chat.files.items.length && chat.draft === '' && chat.storageIssue !== 'unreadable')}
          onclick={() => { clearFailed = false; clearing = true; }}>Clear chat</FormButton>
      </div>
    </div>
    {#if chat.listProblem !== ''}<p class="error" role="alert">{chat.listProblem}</p>
    {:else if chat.listing}<p class="quiet" role="status">Loading local models…</p>
    {:else if chat.models.length === 0}<p class="quiet">No chat models are available on this computer.</p>{/if}
    {#if !chat.listing && (chat.models.length === 0 || chat.listProblem !== '')}
      <details class="setup">
        <summary>Connect a local model</summary>
        <p>Chat registers this computer once for all validated models. Check that it is enrolled on this hub and has a validated copy in Hosting → Models, then refresh models. To intentionally replace previous access, find this computer with <code>anima devices list</code> and run <code>anima model address register --device &lt;device-id&gt;</code> on the same hub.</p>
      </details>
    {/if}
    {#if chat.storageIssue === 'changed'}<p class="error" role="alert">This chat changed in another window. Reload to get its saved history.</p>
    {:else if chat.storageIssue === 'unreadable'}<p class="error" role="alert">The saved chat could not be read. Clear chat to start over.</p>
    {:else if chat.storageIssue === 'unavailable'}<p class="error" role="alert">Chat could not save your latest changes on this computer.</p>
    {:else if key === null}<p class="quiet">This chat is temporary because the signed-in account could not be verified.</p>{/if}
    <Review {chat} />
    <Settings {chat} />
    <div class="input">
      <Editor bind:this={editor} bind:value={chat.draft} label="Message" placeholder="Message the selected model" disabled={chat.pending !== null} onKey={keyboard} />
    </div>
    {#if chat.draftTooLong}<p class="error" role="alert">This message is too long to send or save. Shorten it to continue.</p>
    {:else if chat.messageProblem !== ''}<p class="error" role="alert">{chat.messageProblem}</p>
    {:else if chat.historyFull}<p class="quiet" role="status">{HISTORY_FULL}</p>{/if}
    <div class="actions">
      <Files files={chat.files} problem={chat.draftTooLong ? '' : chat.attachmentProblem} disabled={chat.pending !== null || chat.cancelling} />
      {#if chat.pending !== null}
        <FormButton size="sm" onclick={() => { void chat.stop(); }}>Cancel reply</FormButton>
      {:else}
        {#if chat.cancelling}<p class="quiet" role="status">Stopping reply…</p>{/if}
        <FormButton size="sm" type="submit" tone="primary" aria-keyshortcuts="Control+Enter Meta+Enter" aria-disabled={!chat.canSend}>Send</FormButton>
      {/if}
    </div>
  </form>
</section>

<Modal open={chat.sharing !== ''} title="Share chat context?" preset="sm" onClose={() => (chat.sharing = '')}>
  <p class="destination">Send your message and any attachments to <bdi>{chat.sharing}</bdi>?
    This model will also receive
    {chat.turns.length ? (chat.system.trim() ? 'the previous messages and the system prompt' : 'the previous messages') : 'the system prompt'}.
  </p>
  {#snippet footer()}
    <FormButton data-autofocus onclick={() => (chat.sharing = '')}>Cancel</FormButton>
    <FormButton tone="primary" onclick={() => { void chat.confirmShare(); }}>Share and send</FormButton>
  {/snippet}
</Modal>

<Modal open={clearing} title="Clear this chat?" preset="sm" onClose={() => (clearing = false)}>
  <p>Remove this conversation, its settings and its draft from this computer.</p>
  {#if clearFailed}<p class="error" role="alert">Chat could not clear the saved conversation. Reload and try again.</p>{/if}
  {#snippet footer()}
    <FormButton data-autofocus onclick={() => (clearing = false)}>Cancel</FormButton>
    <FormButton tone="danger" onclick={clear}>Clear chat</FormButton>
  {/snippet}
</Modal>

<style>
  .destination { overflow-wrap: anywhere; }
  .setup { color: var(--text-secondary); font-size: var(--code-text-meta); overflow-wrap: anywhere; }
  .setup p { margin-block-start: var(--space-1); }

  .chat {
    display: flex;
    flex: 1;
    flex-direction: column;
    min-block-size: 0;
    min-inline-size: 0;
    color: var(--text);
    background: var(--surface-base);
  }

  .scroller {
    flex: 1;
    min-block-size: 0;
    overflow: auto;
  }

  .lane,
  .composer {
    box-sizing: border-box;
    inline-size: min(100%, var(--code-lane, 46rem));
    margin-inline: auto;
    padding: var(--space-3) var(--space-4);
  }

  .lane {
    display: flex;
    flex-direction: column;
    gap: var(--space-4);
    min-block-size: 100%;
  }

  h2 {
    margin: auto;
    font-size: var(--text-xl);
    font-weight: var(--weight-medium);
  }

  p {
    margin: 0;
  }

  .sr-only {
    position: absolute;
    inline-size: 1px;
    block-size: 1px;
    overflow: hidden;
    clip-path: inset(50%);
  }

  .user {
    align-self: end;
    max-inline-size: 88%;
    padding: var(--space-2) var(--space-3);
    border-radius: var(--radius-lg);
    background: var(--surface-raised);
    white-space: pre-wrap;
    overflow-wrap: anywhere;
  }

  .answer {
    min-inline-size: 0;
  }

  .model-name,
  .quiet {
    color: var(--text-secondary);
    font-size: var(--text-sm);
    overflow-wrap: anywhere;
  }

  .model-name {
    margin-block-end: var(--space-2);
  }

  .composer {
    display: grid;
    gap: var(--space-2);
    border-block-start: var(--border-thin) solid var(--border-subtle);
  }

  .catalog,
  .actions {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: var(--space-2);
  }

  .actions {
    justify-content: end;
  }

  .clear {
    margin-inline-start: auto;
  }

  .input {
    min-inline-size: 0;
    padding: var(--space-2);
    border: var(--border-thin) solid var(--border-subtle);
    border-radius: var(--radius-md);
    background: var(--surface-raised);
  }

  .input:focus-within {
    border-color: var(--focus-ring);
  }

  .error {
    color: var(--status-down-text);
    font-size: var(--text-sm);
  }
</style>
