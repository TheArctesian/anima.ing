<script lang="ts">
  import ThreadSessions from '$lib/devices/phone/ThreadSessions.svelte';
  import type { Snippet } from 'svelte';
  import type { PendingRequest } from './transcript.svelte';
  import PendingChange from './requests/PendingChange.svelte';
  import { resolve } from '$app/paths';
  import Messages from './inbox/Messages.svelte';
  import CodeIcon from '$lib/code/icons/CodeIcon.svelte';
  import { programName } from '$lib/agent-threads/thread';
  import type { Connection } from '$lib/hub/hub';
  import EmptyState from '$lib/states/EmptyState.svelte';
  import type { MobileCodeApi, RemoteCodeApi } from './api';
  import { followThread, watchSummary } from './live.svelte';
  import ThreadState from './ThreadState.svelte';
  import ThreadControls from './remote/ThreadControls.svelte';
  import type { RecoveryScope } from './remote/recovery';
  import { createConversation, threadTitle } from './transcript.svelte';
  import { threadPlace } from '../inbox/nodes/place';

  let inspect = $state(false);
  let offline = $state(typeof navigator !== 'undefined' && !navigator.onLine);

  interface Props {
    api: MobileCodeApi;
    remote?: RemoteCodeApi;
    scope?: RecoveryScope | null;
    id: string;
    machines: ReadonlyMap<string, string>;
    connection: Connection;
    embedded?: boolean;
    onhistory?: () => void;
    respond?: Snippet<[PendingRequest]>;
  }

  const { api, remote, scope, id, machines, connection, embedded = false, respond, onhistory }: Props = $props();
  let read = $state(() => api.snapshot(id));
  let failure = $state('');
  let staleSummary = $state(false);
  let earlier = $state(0);
  let conversation = $state.raw(createConversation());
  const summary = $derived(conversation.summary);
  const displayedState = $derived(conversation.state);
  let refreshSummary: (() => void) | undefined;
  let live = $state.raw<ReturnType<typeof followThread> | null>(null);
  let latest: HTMLDivElement | undefined = $state();
  let seen = $state<number | null>(null);
  const unread = $derived(seen === null ? 0 : Math.max(0, conversation.messages.length - seen));

  $effect(() => {
    if (!latest || typeof IntersectionObserver === 'undefined') return;
    const end = latest;
    const observer = new IntersectionObserver(([entry]) => {
      seen = entry?.isIntersecting ? null : seen ?? conversation.messages.length;
    });
    observer.observe(end);
    return () => observer.disconnect();
  });

  const displayProgram = $derived(summary?.program === 'codex' || summary?.program === 'claude_code'
    ? programName(summary.program)
    : 'Agent');

  $effect(() => {
    if (connection === 'connected') refreshSummary?.();
  });

  $effect(() => {
    const request = read();
    let active = true;
    let stop: (() => void) | undefined;
    let refreshing = false;

    function stopFollowing(): void {
      active = false;
      refreshSummary = undefined;
      stop?.();
      stop = undefined;
    }

    function refresh(): void {
      if (refreshing) return;
      refreshing = true;
      void api.summary(id).then((result) => {
        refreshing = false;
        if (!active) return;
        staleSummary = !result.ok;
        if (!result.ok && !['UNAUTHENTICATED', 'FORBIDDEN', 'NOT_FOUND'].includes(result.error.code)) return;
        if (!result.ok || result.value === null) {
          stopFollowing();
          live = null;
          conversation = createConversation();
          earlier = 0;
          failure = 'This thread is no longer on the hub.';
          return;
        }
        conversation.acceptSummary(result.value.summary, result.value.lastSequence);
      });
    }

    void request.then((result) => {
      if (!active) return;
      if (!result.ok || result.value === null) {
        failure = result.ok ? 'This thread is no longer on the hub.' : result.error.message;
        return;
      }
      const { summary: thread, entries: recent, lastSequence } = result.value;
      // The hub returns the newest published entries in order, with sequence starting at one.
      const first = Number(recent[0]?.sequence ?? '1');
      earlier = Number.isSafeInteger(first) && first > 1 ? first - 1 : 0;
      for (const entry of recent) conversation.append(entry);
      conversation.acceptSummary(thread, lastSequence);
      const stream = followThread(api, id, lastSequence, conversation.append);
      live = stream;
      refreshSummary = refresh;
      const stopWatching = watchSummary(refresh);
      stop = () => {
        stream.stop();
        stopWatching();
      };
    });
    return stopFollowing;
  });
</script>

<svelte:window ononline={() => { offline = false; }} onoffline={() => { offline = true; }} />

<section class="conversation" class:embedded aria-labelledby="mobile-thread-title">

  {#if !embedded}<nav class:with-heading={summary !== null} aria-label="Code thread">
    {#if onhistory}<button type="button" class="icon-button" aria-label="History" onclick={onhistory}><CodeIcon name="panel-left" size="lg" /></button>
    {:else}<a href={resolve('/code')} aria-label="History"><CodeIcon name="chevron-left" size="lg" /></a>{/if}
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
    {#if failure === ''}
      <p class="notice" role="status">Loading thread…</p>
    {:else}
      <p class="notice" role="status">{failure}</p>
      <button type="button" onclick={() => { failure = ''; read = () => api.snapshot(id); }}>Try again</button>
    {/if}
  {:else}
    <header class="conversation-heading">
      <h1 id="mobile-thread-title">{threadTitle(summary)}</h1>
      <details class="context" bind:open={inspect}><summary>
        <span>{displayProgram}</span>
        <ThreadState state={conversation.pending.length > 0 ? 'needs_you' : displayedState} />
        <CodeIcon name="chevron-down" />
      </summary>
        <span>{threadPlace(summary, machines)}{summary.repository ? ` · ${summary.repository}` : ''}</span>
        {#if inspect && !embedded && !summary.onHub && summary.deviceId && !staleSummary && connection === 'connected'}
          {#key JSON.stringify([id, summary.deviceId])}
            <ThreadSessions thread={id} device={summary.deviceId} />
          {/key}
        {/if}
      </details>
    </header>

    {#if staleSummary}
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
      {#if earlier > 0}<p class="notice">{earlier} earlier entries are not shown.</p>{/if}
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
        <ThreadControls native={!summary.onHub} api={remote} {scope} thread={id} {connection} {transcript}>
          {@render attention()}
        </ThreadControls>
      {/key}
    {:else}
      <div class="conversation-history">{@render transcript()}{@render attention()}</div>
    {/if}
  {/if}
</section>

<style>
  .conversation { position: relative; display: flex; flex-direction: column; min-inline-size: 0; block-size: calc(100dvh - var(--safe-block-start, 0px) - var(--phone-bar-block-size, 0px) - var(--space-8)); }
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
  nav a, nav .icon-button { pointer-events: auto; inline-size: var(--target-min-touch); border-radius: var(--radius-pill); background: var(--surface-raised); }
  nav a[aria-label="New thread"] { margin-inline-start: auto; }

  nav a, button {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: var(--space-1);
    min-block-size: var(--target-min-touch);
    color: var(--text);
    text-decoration: none;
  }

  button {
    padding-inline: var(--space-3);
    border: 0;
    border-radius: var(--space-6);
    background: var(--surface-base);
  }

  .icon-button { padding: 0; min-inline-size: var(--target-min-touch); }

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
  nav:has(.jump) + .conversation-heading { --heading-end: calc(var(--target-min-touch) * 2 + var(--space-5)); }

  h1 {
    margin: 0 0 var(--space-2);
    font-size: var(--text-lg);
    line-height: var(--leading-tight);
    overflow-wrap: anywhere;
  }

  .context, .notice, .pending p {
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
  .conversation-heading h1, .context summary {
    padding-inline: var(--heading-side) var(--heading-end, var(--heading-side));
  }
  .conversation-heading h1 { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; margin: 0; font-weight: var(--weight-medium); }
  .conversation-heading:has(details[open]) h1 { white-space: normal; }
  .context summary { display: flex; align-items: center; flex-wrap: wrap; justify-content: center; gap: var(--space-2); min-block-size: var(--target-min-touch); margin-block-start: calc(-1 * var(--space-5)); padding-block-start: var(--space-5); box-sizing: border-box; cursor: pointer; }
  .context summary::-webkit-details-marker { display: none; }
  .context[open] summary :global(svg) { transform: rotate(180deg); }
  .context > span { display: block; padding-block-start: var(--space-2); }
  .embedded .conversation-heading { --heading-side: 0px; }
</style>
