<script lang="ts">
  import { onMount, tick, untrack } from 'svelte';
  import { fade } from '$lib/motion/roles/transitions';
  import FormButton from '$lib/forms/FormButton.svelte';
  import Modal from '$lib/forms/modal/Modal.svelte';
  import { localPicker } from '../local.svelte';
  import type { MenuEntry } from '../../kit/menu';
  import Starters from './composer/Starters.svelte';
  import Composer from './composer/Composer.svelte';
  import Notices from './composer/Notices.svelte';
  import Exchange from './view/Exchange.svelte';
  import Header from './view/Header.svelte';
  import { Follow } from './view/follow.svelte';
  import ToEnd from './view/ToEnd.svelte';
  import { cardTop, fitGreeting, glide, rise } from './view/arrive';
  import { cloudLabel, cloudModel } from './cloud';
  import type { Discover } from './native';
  import type { Turn } from './record';
  import { PlainConversation } from './chat.svelte';

  interface Props {
    origin: string;
    key: string | null;
    selection?: { model: string } | undefined;
    discover?: Discover;
    title?: string | undefined;
    /** No list stands before this chat, so its band leaves room for the mode switch. */
    inset?: boolean;
    /** What the owner of the saved chats offers for this one, in the menu of the head. */
    actions?: readonly MenuEntry[];
    onaction?: (action: string) => void;
    onsaved?: (draft: string, turns: readonly Turn[]) => void;
  }

  const { origin, key, selection, discover, title = 'Chat', inset = true, actions = [], onaction, onsaved }: Props = $props();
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
  let form = $state<HTMLElement>();
  const follow = new Follow(() => chat.pending !== null);
  let clearing = $state(false);
  let clearFailed = $state(false);
  let composer: Composer | undefined = $state();
  let draftReady = $state(false);
  const empty = $derived(chat.turns.length === 0 && chat.pending === null);
  /** The turn that runs keeps its place, and its elements, when it becomes a saved turn. */
  const rows = $derived(chat.pending === null ? chat.turns : [...chat.turns.filter(({ id }) => id !== chat.pending?.id), chat.pending]);
  const busy = $derived(chat.pending !== null || chat.cancelling);
  const entries = $derived<MenuEntry[]>([
    { kind: 'choice', id: 'refresh', label: 'Refresh models', icon: 'refresh-cw', disabled: chat.listing || busy },
    { kind: 'choice', id: 'clear', label: 'Clear chat…', icon: 'rotate-ccw',
      disabled: busy || (chat.turns.length === 0 && !chat.customized && !chat.files.items.length && chat.draft === '' && chat.storageIssue !== 'unreadable') },
    ...(actions.length ? [{ kind: 'line' } as const, ...actions] : []),
  ]);
  const destination = $derived(cloudModel(chat.sharing));
  const shared = $derived([chat.turns.length ? 'the previous messages' : '', chat.system.trim() ? 'the system prompt' : ''].filter(Boolean).join(' and '));
  /** The conversation keeps its label once a cloud model answered in it. */
  const cloud = $derived(chat.cloud ?? chat.turns.map(({ model }) => cloudModel(model)).find((model) => model !== undefined));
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

  const running = $derived(chat.pending?.id);
  let stood: number | undefined;
  let wasEmpty = true;

  $effect.pre(() => {
    void empty;
    void running;
    stood = form && cardTop(form);
  });

  /** A send or a return to the new chat moves; a saved chat that opens does not. */
  $effect(() => {
    const [top, sent, turned] = [stood, running !== undefined, empty !== wasEmpty];
    stood = undefined;
    wasEmpty = empty;
    if (top === undefined || !form || !scroller) return;
    if (turned && (empty || sent)) glide(form, top);
    if (!sent) return;
    // The message is measured at the scroll position that it will have.
    if (untrack(() => follow.following)) scroller.scrollTop = scroller.scrollHeight;
    rise(scroller, top);
  });

  /** The heading of a new chat leaves at once when a saved chat takes its place. */
  function headingFade(node: Element): ReturnType<typeof fade> {
    const play = fade(node);
    return (options) => (!empty && chat.pending === null ? {} : play(options));
  }

  $effect(() => {
    if (chat.pending !== null || chat.turns.length > 0) follow.stay();
  });

  $effect(() => {
    if (!draftReady) return;
    chat.save(savedDraft, chat.turns);
    if (!chat.storageIssue && !chat.draftTooLong) untrack(() => onsaved?.(savedDraft, chat.turns));
  });

  // A failed follow-up inserts its notice above the draft. Keep it in view without moving focus.
  $effect(() => {
    if (!empty && chat.messageProblem && form) form.scrollTop = 0;
  });

  export function canLeave(): boolean {
    return draftReady && !chat.files.reading && !chat.files.items.length && !chat.pending && !chat.cancelling && !chat.draftTooLong
      && (!chat.storageIssue || (chat.storageIssue === 'unreadable' && !chat.draft));
  }

  export function removeSaved(): boolean {
    return chat.clear();
  }

  function ask(): void {
    void chat.ask();
    sent();
  }

  function share(): void {
    void chat.confirmShare();
    sent();
  }

  /** A question about sharing may come first, or stop the message: only one that is on its way takes the reader to the end. */
  function sent(): void {
    if (chat.pending !== null) follow.following = true;
  }

  function choose(id: string): void {
    if (id === 'refresh') void chat.loadModels();
    else if (id === 'clear') {
      clearFailed = false;
      clearing = true;
    } else onaction?.(id);
  }

  function jump(event: MouseEvent): void {
    if (event.detail === 0) scroller?.focus({ preventScroll: true });
    follow.glide();
  }

  function clear(event: MouseEvent & { currentTarget: HTMLButtonElement }): void {
    if (!chat.clear()) {
      clearFailed = true;
      if (chat.storageIssue === 'changed') {
        event.currentTarget.parentElement?.querySelector<HTMLButtonElement>('[data-autofocus]')?.focus();
      }
      return;
    }
    clearing = false;
    follow.following = true;
    void tick().then(() => composer?.focus());
  }
</script>

{#snippet notices()}<Notices {chat} temporary={key === null} />{/snippet}

<section class="chat" class:empty aria-label="Conversation" data-switch-room={inset ? '' : undefined}>
  <Header {title} cloud={cloud ? cloudLabel(cloud) : ''} {entries} onChoose={choose} />
  <div class="scroller" role="region" aria-label="Messages" tabindex="-1" bind:this={scroller} onscroll={follow.scrolled} {@attach follow.attach}>
    <div class="lane">
      {#each rows as turn (turn.id)}<Exchange {turn} stats={chat.stats.get(turn.id)} streaming={turn.id === running} waiting={turn.id === running ? chat.progress : ''} />{/each}
    </div>
  </div>
  <form class="composer" bind:this={form} aria-label="Chat composer" onsubmit={(event) => { event.preventDefault(); ask(); }}>
    {#if empty}<h2 {@attach (heading) => fitGreeting(heading, scroller)} transition:headingFade>
      What can I help with?
      <svg aria-hidden="true" viewBox="0 0 128 52" fill="none" stroke="currentColor" stroke-linejoin="round" stroke-linecap="round">
        <path d="M3 38C23 49 55 39 50 26C45 15 27 33 48 41Q64 47 84 30" stroke-width="1.5" stroke-dasharray="3 5" />
        <path d="M78 20L120 5L108 43L96 30L90 37V25Z" fill="var(--accent-tint)" stroke-width="2" />
        <path d="M90 37V25L120 5L96 30Z" fill="currentColor" />
        <path d="M69 8V16M65 12H73M118 37V43M115 40H121" stroke-width="1.5" />
      </svg>
    </h2>{/if}
    <ToEnd shown={!follow.following && !empty} onclick={jump} />
    {#if !empty}{@render notices()}{/if}
    <Composer bind:this={composer} {chat} onask={ask} />
    {#if empty}{@render notices()}{/if}
  </form>
  {#if empty}
    <div class="below">
      {#if !chat.draft && !chat.files.items.length && chat.model && !chat.storageIssue && !chat.listProblem}
        <Starters onpick={(prompt) => composer?.start(prompt)} />
      {/if}
    </div>
  {/if}
</section>

<Modal open={chat.sharing !== ''} title={destination ? `Send to ${destination.provider}?` : 'Share chat context?'} preset="sm" onClose={() => (chat.sharing = '')}>
  {#if destination}
    <p class="destination">{destination.name} runs in the cloud. Your message and any attachments{shared ? ', with ' + shared + ',' : ''} leave your machines and go to {destination.provider}.
      Replies count toward the limits of your {destination.plan} plan. {destination.adds ?? ''}</p>
  {:else}
  <p class="destination">Send your message and any attachments to <bdi>{chat.sharing}</bdi>?
    This model will also receive
    {chat.turns.length ? (chat.system.trim() ? 'the previous messages and the system prompt' : 'the previous messages') : 'the system prompt'}.
  </p>
  {/if}
  {#snippet footer()}
    <FormButton data-autofocus onclick={() => (chat.sharing = '')}>Cancel</FormButton>
    <FormButton tone="primary" onclick={share}>{destination ? `Send to ${destination.provider}` : 'Share and send'}</FormButton>
  {/snippet}
</Modal>

<Modal reflow solid open={clearing} title="Clear this chat?" preset="sm" onClose={() => (clearing = false)}>
  <p>Remove this conversation, its settings and its draft from this computer.</p>
  {#if clearFailed}
    <p class="error" role="alert">
      {chat.storageIssue === 'changed'
        ? 'This chat changed in another window. Cancel, then reload to review the newer draft.'
        : 'Chat could not clear this conversation. Nothing was removed. Try again or cancel.'}
    </p>
  {/if}
  {#snippet footer()}
    <FormButton data-clear-action data-autofocus onclick={() => (clearing = false)}>Cancel</FormButton>
    {#if !clearFailed || chat.storageIssue !== 'changed'}
      <FormButton data-clear-action tone="danger" onclick={clear}>Clear chat</FormButton>
    {/if}
  {/snippet}
</Modal>

<style>
  @media (max-width: 36rem), (max-height: 28rem) {
    /* Keep the touch area inside the two borders even on fractional dialog coordinates. */
    :global([data-form-reflow] .actions button[data-clear-action]) {
      min-block-size: calc(var(--target-min-touch) + 2 * var(--border-thin));
    }
  }

  .destination { overflow-wrap: anywhere; }

  .chat {
    container: conversation / size;
    max-block-size: calc(100dvh - var(--phone-bar-block-size, 0px));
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
    /* Follow owns the scroll position. Anchoring to the rising prompt pulls a fast reply out of view. */
    overflow-anchor: none;
  }

  .scroller:focus-visible {
    outline: var(--border-focus) solid var(--focus-ring);
    outline-offset: calc(var(--border-focus) * -1);
  }

  .lane,
  .composer {
    display: flex;
    flex-direction: column;
    box-sizing: border-box;
    inline-size: min(100%, var(--code-lane, 46rem) + var(--space-4) * 2);
    margin-inline: auto;
    padding: var(--space-4);
  }

  .lane {
    gap: var(--space-8);
    min-block-size: 100%;
    /* A message that starts below its place must not make the lane longer. */
    overflow-y: clip;
  }

  .composer {
    position: relative;
    flex: none;
    gap: var(--space-2);
    padding-block-start: 0;
  }

  /* A new chat: the question and the composer stand together near the middle of the window. */
  .empty .scroller { flex: 1 1 0; }
  .empty .composer { gap: var(--space-4); }

  /* The room below is not part of the composer, which would then reach out of the window while it moves. */
  .below {
    flex: 1 1 0;
    min-block-size: 0;
    container: suggestions / size;
  }

  /* Out of the layout and tied to the composer, so it can fade while the composer moves. */
  h2 {
    position: absolute;
    inset-block-end: 100%;
    padding-block-end: var(--space-5);
    inset-inline: var(--space-4);
    margin: 0;
    font-size: var(--text-2xl);
    font-weight: var(--weight-medium);
    display: flex;
    gap: var(--space-2);
    align-items: center;
    flex-direction: column-reverse;
    text-align: center;
    text-wrap: balance;
  }

  h2 svg {
    flex: none;
    inline-size: min(25cqi, 7rem);
    background: radial-gradient(ellipse closest-side, var(--accent-tint), transparent);
    color: var(--accent);
  }

  @container conversation (width < 22rem) {
    h2 svg { display: none; }
    h2 { padding-block-end: var(--space-2); }
  }

  /* Keep measuring the greeting and its gap while the draft fills the available space. */
  h2:global([data-crowded]) { visibility: hidden; }

  /* Reserve space for the editor and its actions when the greeting would cover the header. */
  @container conversation (height < 32rem) {
    h2 { display: none; }
    .lane { padding: var(--space-2); }
    .chat:not(.empty) .scroller { min-block-size: var(--target-min-touch); }
    .chat .composer {
      flex-shrink: 1;
      gap: var(--space-1);
      padding: var(--border-focus) var(--space-2) var(--space-2);
      overflow: auto;
      overscroll-behavior: contain;
    }
  }

  /* At keyboard height allow room for the last reply and its actions. */
  @container conversation (height < 16rem) {
    .chat:not(.empty) .scroller { min-block-size: clamp(var(--target-min-touch), 35cqh, 4rem); }
  }

  p { margin: 0; }
  .error {
    color: var(--status-down-text);
    font-size: var(--text-sm);
  }
</style>
