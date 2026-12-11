<script lang="ts">
  import type { Snippet } from 'svelte';
  import type { PendingRequest } from './transcript.svelte';
  import { changedFiles, total } from '../panel/diff/patch';
  import { resolve } from '$app/paths';
  import CodeIcon from '$lib/code/icons/CodeIcon.svelte';
  import { programName } from '$lib/agent-threads/thread';
  import Markdown from '$lib/agent-threads/view/Markdown.svelte';
  import type { Connection } from '$lib/hub/hub';
  import EmptyState from '$lib/states/EmptyState.svelte';
  import type { MobileCodeApi, RemoteCodeApi } from './api';
  import { followThread, watchSummary } from './live.svelte';
  import ThreadState from './ThreadState.svelte';
  import ThreadControls from './remote/ThreadControls.svelte';
  import type { RecoveryScope } from './remote/recovery';
  import { createConversation, threadTitle } from './transcript.svelte';
  import { threadPlace } from '../inbox/nodes/place';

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
    {#if conversation.messages.length > 0}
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
      <h1 id="mobile-thread-title">{threadTitle(summary.title)}</h1>
      <details class="context"><summary>
        <span>{displayProgram}</span>
        <ThreadState state={conversation.pending.length > 0 ? 'needs_you' : displayedState} />
        <CodeIcon name="chevron-down" />
      </summary>
        <span>{threadPlace(summary, machines)}{summary.repository ? ` · ${summary.repository}` : ''} · {displayProgram}</span>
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
            <div class="request">
              <h3>{request.title}</h3>
              {#if request.subject !== ''}<pre>{request.subject}</pre>{/if}
              {#if request.diff !== ''}
                {@const files = changedFiles(request.diff)}
                {@const counts = total(files)}
                <details>
                  <summary>View changes{#if files.length} · +{counts.additions} −{counts.deletions}{/if}</summary>
                  {#each files as file (file)}
                    <details>
                      <summary>{file.path} · +{file.additions} −{file.deletions}</summary>
                      <pre>{file.patch}</pre>
                    </details>
                  {/each}
                  {#if files.length}
                    <details><summary>Full patch</summary><pre>{request.diff}</pre></details>
                  {:else}
                    <pre>{request.diff}</pre>
                  {/if}
                </details>
              {/if}
              {#if respond}{@render respond(request)}{/if}
            </div>
          {/each}
          {#if !respond}<p>Open the thread on its computer to respond.</p>{/if}
        </section>
      {/if}
    {/snippet}

    {#snippet transcript()}
      <div class="transcript">
      {#if earlier > 0}<p class="notice">{earlier} earlier entries are not shown.</p>{/if}
      {#if conversation.messages.length === 0}
        <EmptyState title="No shared messages" line="New messages appear here when the computer shares this thread’s transcript." />
      {:else}
        <ol aria-label="Recent messages">
          {#each conversation.messages as message (message.sequence)}
            <li class:prompt={message.role === 'you'}>
              <h2>{message.role === 'you' ? 'You' : message.role === 'notice' ? 'Transcript notice' : displayProgram}</h2>
              <Markdown text={message.text} />
            </li>
          {/each}
        </ol>
        <div class="latest" bind:this={latest}></div>
      {/if}
      </div>
    {/snippet}
    {#if remote && scope}
      {#key scope}
        <ThreadControls api={remote} {scope} thread={id} {connection} {transcript}>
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
  nav.with-heading { position: absolute; inset-inline: 0; inset-block-start: 0; margin-block-end: 0; }
  nav a, nav .icon-button { inline-size: var(--target-min-touch); border-radius: var(--radius-pill); background: var(--surface-raised); }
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
    min-inline-size: var(--target-min-touch);
    padding-inline: 0;
  }

  header {
    padding-block-end: var(--space-4);

  }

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

  h2, h3 {
    margin: 0 0 var(--space-2);
    font-size: var(--text-sm);
    font-weight: var(--weight-medium);
  }

  .request {
    margin-block-start: var(--space-3);
    padding-block-start: var(--space-3);
    border-block-start: var(--border-thin) solid var(--border-subtle);
  }

  pre {
    margin: var(--space-2) 0;
    font-family: var(--font-mono);
    font-size: var(--text-sm);
    white-space: pre-wrap;
    overflow-wrap: anywhere;
  }

  .pending p { margin: var(--space-2) 0 0; }

  ol {
    display: grid;
    gap: var(--space-6);
    margin: var(--space-6) 0;
    padding: 0;
    list-style: none;
  }

  li {
    min-inline-size: 0;
    padding: var(--space-2) 0;
    border: 0;
    border-radius: var(--space-6);
    overflow-wrap: anywhere;
  }

  .latest { block-size: var(--border-thin); scroll-margin-block-end: var(--space-3); }

  .prompt {
    box-sizing: border-box;
    justify-self: end;
    max-inline-size: 90%;
    padding: var(--space-3) var(--space-4);
    background: var(--surface-base);
  }
  .context summary { display: flex; align-items: center; flex-wrap: wrap; gap: var(--space-2); min-block-size: var(--target-min-touch); font-size: var(--text-xs); cursor: pointer; }
  .context > span { display: block; padding-block: var(--space-2); }
  .conversation-heading { min-block-size: var(--target-min-touch); margin-inline: calc(var(--target-min-touch) + var(--space-2)) calc(var(--target-min-touch) * 2 + var(--space-5)); padding-block-end: var(--space-4); }
  .conversation-heading h1 { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; margin-block-end: 0; }
  .embedded .conversation-heading { margin-inline: 0; }
</style>
