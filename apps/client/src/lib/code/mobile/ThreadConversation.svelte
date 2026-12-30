<script lang="ts">
  import ThreadContext from './inbox/ThreadContext.svelte';
  import { untrack, type Snippet } from 'svelte';
  import type { MarkChange } from '$lib/agent-threads/listing/shelf';
  import type { PendingRequest } from './transcript.svelte';
  import PendingChange from './requests/PendingChange.svelte';
  import { resolve } from '$app/paths';
  import { followEnd } from './inbox/follow-end';
  import Messages from './inbox/Messages.svelte';
  import CodeIcon from '$lib/code/icons/CodeIcon.svelte';
  import { isProgram, programName } from '$lib/agent-threads/thread';
  import type { Connection } from '$lib/hub/hub';
  import EmptyState from '$lib/states/EmptyState.svelte';
  import type { MobileCodeApi, RemoteCodeApi } from './api';
  import EarlierTurns from '../timeline/history/EarlierTurns.svelte';
  import { listsOf, scrollingList } from '../timeline/history/near-top';
  import MarkButtons from './inbox/MarkButtons.svelte';
  import { threadShelf } from './order';
  import { keepsMarks } from '$lib/agent-threads/hub/marks.svelte';
  import { ThreadReader } from './threads/reader.svelte';
  import { termsProgram } from '../terms/place';
  import ThreadControls from './remote/ThreadControls.svelte';
  import type { RecoveryScope } from './remote/recovery';
  import { threadTitle } from './transcript.svelte';

  let offline = $state(typeof navigator !== 'undefined' && !navigator.onLine);

  interface Props {
    api: MobileCodeApi;
    remote?: RemoteCodeApi;
    scope?: RecoveryScope | null;
    id: string;
    machines: ReadonlyMap<string, string>;
    connection: Connection;
    embedded?: boolean;
    recoveryWarning?: string;
    onhistory?: () => void;
    respond?: Snippet<[PendingRequest]>;
  }

  const { api, remote, scope, id, machines, connection, embedded = false, recoveryWarning, respond, onhistory }: Props = $props();
  /** The agent that reads a prompt of this thread, for the terms confirmation. */
  const agent = $derived.by(() => {
    const program = summary === null ? null : termsProgram(summary.program);
    return summary === null || program === null ? undefined : { device: summary.deviceId ?? null, program };
  });
  const reader = untrack(() => new ThreadReader(api, id));
  const conversation = $derived(reader.conversation);
  const summary = $derived(reader.summary);
  const live = $derived(reader.live);
  const displayedState = $derived(conversation.state);
  const shelf = $derived(summary === null ? 'active' : threadShelf(summary, new Date(), scope?.pins.has(id) === true).shelf);
  const marked = $derived(!embedded && scope != null && summary !== null && keepsMarks(summary));
  /** Why the last settle, snooze or wake did not work. */
  let refusal = $state('');
  let latest: HTMLDivElement | undefined = $state();
  /** The sequence of the newest message when the reader left the end; `null` at the end. Earlier turns that load are not unread. */
  let seen = $state<number | null>(null);
  const unread = $derived.by(() => {
    const last = seen;
    return last === null ? 0 : conversation.messages.filter((message) => Number(message.sequence) > last).length;
  });

  $effect(() => {
    if (!latest || typeof IntersectionObserver === 'undefined') return;
    const end = latest;
    const observer = new IntersectionObserver(([entry]) => {
      seen = entry?.isIntersecting ? null : seen ?? Number(conversation.messages.at(-1)?.sequence ?? '0');
    });
    observer.observe(end);
    return () => observer.disconnect();
  });

  // A late composer or larger text can move the end. Compare with the
  // previous scroll range before the transcript and viewport both reflow.
  $effect(() => {
    const transcript = latest?.parentElement;
    const history = transcript?.closest<HTMLElement>('.conversation-history');
    if (!history || !transcript || embedded || typeof ResizeObserver === 'undefined') return;
    return followEnd(history, transcript, () => seen === null);
  });

  /** A reader at the end stays there as the conversation grows; it opens at the end. */
  $effect(() => {
    void conversation.messages.at(-1);
    // The end leaves the page before the thread that left the hub does: then it is null.
    if (latest == null || untrack(() => seen) !== null) return;
    const list = scrollingList(listsOf(latest));
    if (list !== undefined) list.scrollTop = list.scrollHeight;
  });

  const displayProgram = $derived(summary !== null && isProgram(summary.program) ? programName(summary.program) : 'Agent');

  $effect(() => {
    if (connection === 'connected') reader.refresh();
  });

  $effect(() => reader.watch());

  async function mark(change: MarkChange): Promise<void> {
    refusal = '';
    const words = await reader.mark(change);
    if (words !== null) refusal = `This thread did not change. ${words}`;
  }
</script>

<svelte:window ononline={() => { offline = false; }} onoffline={() => { offline = true; }} />

<section class="conversation" class:embedded aria-labelledby="mobile-thread-title">

  {#if !embedded}<nav class:with-heading={summary !== null} aria-label="Code thread">
    {#if onhistory}<button type="button" class="icon-button" aria-label="History" onclick={onhistory}><CodeIcon name="history" size="lg" /></button>
    {:else}<a href={resolve('/code')} aria-label="History"><CodeIcon name="chevron-left" size="lg" /></a>{/if}
    {#if marked && summary !== null}<MarkButtons title={threadTitle(summary)} {shelf} asks={displayedState === 'needs_you'} single onmark={mark} />{/if}
    <a href={resolve('/code?new')} aria-label="New thread"><CodeIcon name="square-pen" size="lg" /></a>
    {#if seen !== null && conversation.messages.length > 0}
      <button class="jump" type="button" onclick={() => latest?.scrollIntoView({ block: 'end' })} aria-label={unread ? `Jump to latest message, ${String(unread)} unread` : 'Jump to latest message'}>
        {#if unread}<span>{unread > 99 ? '99+' : unread}</span>{/if}
        <CodeIcon name="arrow-down" size="md" />
      </button>
    {/if}
  </nav>{/if}

  {#if summary === null}
    <h1 id="mobile-thread-title">Thread</h1>
  {:else}
    <header class="conversation-heading">
      <h1 id="mobile-thread-title">{threadTitle(summary)}</h1>
      <ThreadContext {summary} {machines} {displayProgram}
        state={conversation.pending.length > 0 ? 'needs_you' : displayedState}
        available={!embedded && !reader.stale && connection === 'connected'}>
        {#if marked}<MarkButtons title={threadTitle(summary)} {shelf} asks={displayedState === 'needs_you'} words onmark={mark} />{/if}
      </ThreadContext>
    </header>
  {/if}
  {#if recoveryWarning}<p class="notice recovery" role="status">{recoveryWarning}</p>{/if}

  {#if summary === null}
    {#if reader.failure === ''}
      <p class="notice" role="status">Loading thread…</p>
    {:else}
      <p class="notice" role="status">{reader.failure}</p>
      <button type="button" onclick={() => { reader.retry(); }}>Try again</button>
    {/if}
  {:else}
    {#if refusal !== ''}<p class="notice" role="alert">{refusal}</p>{/if}

    {#if reader.stale}
      <p class="notice" role="status">Couldn’t refresh this thread. Showing the last known state.</p>
    {/if}

    {#if live?.error}
      <div class="reconnect">
        <p class="notice" role="status">{live.error}</p>
        <button type="button" onclick={() => live?.resume()}>Reconnect</button>
      </div>
    {:else if connection !== 'connected'}
      <p class="notice" role="status">{offline ? 'This phone is offline. Check Wi-Fi or mobile data.' : 'Reconnecting to the hub…'}</p>
    {/if}

    {#snippet attention()}
      {#if conversation.pending.length > 0 || displayedState === 'needs_you'}
        <section class="pending" aria-labelledby="mobile-pending-title">
          <h2 id="mobile-pending-title"><CodeIcon name="shield-question" /> Needs you</h2>
          {#each conversation.pending as request (request.id)}
            <PendingChange {request} />
            {#if respond}{@render respond(request)}{/if}
          {/each}
          {#if !respond}<p>Open the thread on its computer to respond.</p>{/if}
        </section>
      {/if}
    {/snippet}

    {#snippet transcript()}
      <div class="transcript">
      <EarlierTurns more={reader.hasEarlier} loading={reader.loadingEarlier} problem={reader.earlierProblem} retry={!reader.earlierUnserved}
        load={(beforeAppend) => void reader.loadEarlier(beforeAppend)} />
      {#if conversation.messages.length === 0}
        <div class:quiet-thread={!embedded && !conversation.pending.length && displayedState !== 'needs_you'}>
          <span class="empty-mark"><CodeIcon name="message-square-dashed" size="lg" /></span>
          <EmptyState title="No shared messages" line={displayedState === 'stopped' ? 'This session has stopped. Check the conversation on the computer that ran it.' : 'Messages appear here when the computer shares this conversation.'}>
            {#snippet action()}
              {#if !embedded && onhistory && displayedState === 'stopped'}<button type="button" onclick={onhistory}>Browse history</button>{/if}
            {/snippet}
          </EmptyState>
        </div>
      {:else}
        <Messages messages={conversation.messages} program={summary.program} {displayProgram} />
        <div class="latest" bind:this={latest}></div>
      {/if}
      </div>
    {/snippet}
    {#if remote && scope}
      {#key scope}
        <ThreadControls native={!summary.onHub} api={remote} {scope} thread={id} {connection} {agent} {transcript}>
          {@render attention()}
        </ThreadControls>
      {/key}
    {:else}
      <div class="conversation-history">{@render transcript()}{@render attention()}</div>
    {/if}
  {/if}
</section>

<style>
  .conversation { position: relative; display: flex; flex-direction: column; min-inline-size: 0; block-size: calc(100dvh - var(--safe-block-start, 0px) - var(--phone-bar-block-size, 0px) - var(--thread-clearance, var(--space-8))); }
  .conversation:not(.embedded) { container: phone-thread / inline-size; }
  .conversation:not(.embedded):has(> button, > .reconnect) {
    overflow-y: auto;
    scroll-padding-block: var(--space-1);
  }
  .reconnect { padding-block: var(--space-2); }
  .reconnect .notice { margin: 0; line-height: var(--leading-tight); }
  .conversation > .notice:has(+ button) { margin-block: var(--space-2); line-height: var(--leading-tight); }
  .conversation.embedded { block-size: auto; }
  .transcript { min-inline-size: 0; font-size: var(--text-lg); }

  nav, .reconnect {
    display: flex;
    align-items: center;
    justify-content: space-between;
    flex-wrap: wrap;
    gap: var(--space-2) var(--space-3);
  }

  nav { flex-wrap: nowrap; margin-block-end: var(--space-3); }
  nav.with-heading { pointer-events: none; position: absolute; inset-inline: 0; inset-block-start: 0; margin-block-end: 0; }
  nav a, nav :global(.icon-button) { pointer-events: auto; inline-size: var(--target-min-touch); border-radius: var(--radius-pill); background: var(--surface-raised); }
  nav > :global(:nth-child(2)) { margin-inline-start: auto; }

  nav a, nav :global(.icon-button), button {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: var(--space-1);
    min-block-size: var(--target-min-touch);
    color: var(--text);
    text-decoration: none;
  }

  button { padding-inline: var(--space-3); border: 0; border-radius: var(--space-6); background: var(--surface-base); }
  .conversation > button, .reconnect > button { font: inherit; font-size: var(--text-sm); font-weight: var(--weight-medium); }

  nav :global(.icon-button) { padding: 0; border: 0; min-inline-size: var(--target-min-touch); }

  .jump {
    position: relative;
    pointer-events: auto;
    inline-size: var(--target-min-touch);
    padding: 0;
    background: var(--surface-raised);
  }
  .jump span {
    position: absolute;
    inset-block-start: calc(-1 * var(--space-1));
    inset-inline-end: 0;
    padding-inline: var(--space-1);
    border-radius: var(--radius-pill);
    background: var(--accent);
    color: var(--on-accent);
    font-size: var(--text-xs);
  }
  /* The title keeps clear of the buttons at the end: two of them, or three. */
  nav:has(> :global(:nth-child(3))) + .conversation-heading { --heading-end: calc(var(--target-min-touch) * 2 + var(--space-5)); }
  nav:has(> :global(:nth-child(4))) + .conversation-heading { --heading-end: calc(var(--target-min-touch) * 3 + var(--space-6)); }

  h1 {
    margin: 0 0 var(--space-2);
    font-size: var(--text-lg);
    line-height: var(--leading-tight);
    overflow-wrap: anywhere;
  }

  .recovery { margin: 0 0 var(--space-1); line-height: var(--leading-tight); }
  .notice, .pending p {
    color: var(--text-secondary);
    font-size: var(--text-sm);
    overflow-wrap: anywhere;
  }

  .pending {
    margin-block-start: var(--space-4);
    padding: var(--space-3);
    border: 0;
    border-radius: var(--space-6);
    background: var(--status-degraded-wash);
  }

  .pending h2 {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    color: var(--status-degraded-text);
  }

  h2 {
    margin: 0 0 var(--space-2);
    font-size: var(--text-sm);
    font-weight: var(--weight-medium);
  }

  .pending p { margin: var(--space-2) 0 0; }

  .empty-mark { display: none; }
  .quiet-thread { display: grid; justify-items: center; align-content: center; min-block-size: 60dvh; }
  .quiet-thread .empty-mark { display: grid; place-items: center; inline-size: var(--space-16); block-size: var(--space-16); border-radius: var(--space-5); background: var(--accent-tint); color: var(--accent); }
  .quiet-thread button { background: var(--surface-raised); font: inherit; padding-inline: var(--space-5); }
  .latest { block-size: var(--border-thin); scroll-margin-block-end: var(--space-3); }
  .conversation-heading {
    text-align: center;
    --heading-side: calc(var(--target-min-touch) + var(--space-2));
    padding-block-end: var(--space-3);
    border-block-end: var(--border-thin) solid var(--border-subtle);
  }
  .conversation-heading h1 {
    padding-inline: var(--heading-side) var(--heading-end, var(--heading-side));
  }
  .conversation-heading h1 { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; margin: 0; font-weight: var(--weight-medium); }
  .conversation-heading:has(:global(details[open])) h1 { white-space: normal; }
  .embedded .conversation-heading { --heading-side: 0px; }

  /* Stack the toolbar when its controls would squeeze the title into a few letters. */
  @container phone-thread (inline-size < 20rem) {
    /* Leave room for a focused multi-line path when large type stacks the toolbar. */
    nav.with-heading { position: static; margin-block-end: var(--space-1); }
    nav.with-heading + .conversation-heading:has(h1) {
      & h1 { padding-inline: 0; }
      & :global(.context) { --heading-side: 0px; --heading-end: 0px; }
      padding-block-end: var(--space-2);
    }
  }
  /* When typing at large text sizes, a single row leaves room for the draft warning. */
  @container phone-thread (block-size < 14rem) and (inline-size >= 300px) {
    nav.with-heading { position: absolute; margin-block-end: 0; }
    nav.with-heading + .conversation-heading:has(h1) h1 {
      padding-inline: var(--heading-side) var(--heading-end, var(--heading-side));
    }
  }
  @container phone-thread (inline-size < 12rem) {
    nav.with-heading + .conversation-heading:has(h1) { padding-block-end: var(--space-1); }
  }
</style>
