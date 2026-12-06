<script module lang="ts">
  interface PendingTerminal {
    session: string;
    pane: 'chosen' | 'split';
  }

  export interface TerminalLayout {
    chosen?: string | undefined;
    split?: string | undefined;
    unresolved?: PendingTerminal | undefined;
    history?: boolean;
  }
</script>

<script lang="ts">
  import { onMount, tick } from 'svelte';
  import { LIVE_TERMINAL_LIMIT, type TerminalReply } from '$lib/agent-threads/workspace/terminal';
  import type { AddDraftContext } from '../../../composer/context/context';
  import type { TerminalCaller } from './calls';
  import LocalTerminalDrawer from './LocalTerminalDrawer.svelte';

  interface Props {
    thread: string;
    worktree: string | undefined;
    calls: TerminalCaller;
    onContext: AddDraftContext;
    sideDraft: boolean;
    onPreview: ((thread: string, port: string) => void) | undefined;
    requestedSession?: string | undefined;
    remembered: TerminalLayout;
    namedOnly?: boolean;
  }

  const { thread, worktree, calls, onContext, sideDraft, onPreview, requestedSession, remembered, namedOnly = false }: Props = $props();
  const fieldId = $props.id();
  let drawer = $state<LocalTerminalDrawer>();
  let splitDrawer = $state<LocalTerminalDrawer>();
  let splitButton = $state<HTMLButtonElement>();
  let sessions = $state<readonly string[]>();
  let completed = $state<readonly string[]>([]);
  let withHistory = $state(false);
  let chosen = $state<string>();
  let split = $state<string>();
  let creating = $state(false);
  let unresolved = $state.raw<PendingTerminal>();
  let problem = $state<string>();
  let current = $state(false);
  let choicesMade = 0;

  onMount(() => {
    current = true;
    if (requestedSession === undefined) void restore();
    return () => { current = false; };
  });

  $effect(() => {
    if (current && requestedSession !== undefined) void showScript(requestedSession);
  });

  async function showScript(session: string): Promise<void> {
    const before = choicesMade;
    const available = await refresh();
    if (!current || requestedSession !== session || choicesMade !== before) return;
    if (available?.includes(session) !== true) {
      problem = 'The runner could not find the terminal for this script launch.';
      return;
    }
    problem = undefined;
    if (split === session) await showSplit(session);
    else await choose(session);
  }

  async function restore(): Promise<void> {
    const actual = await refresh();
    if (!current || requestedSession !== undefined || actual === undefined) return;
    chosen = actual.find((session) => session === remembered.chosen);
    split = actual.find((session) => session === remembered.split && session !== chosen);
    const pending = remembered.unresolved;
    if (pending !== undefined && actual.includes(pending.session)) {
      remembered.unresolved = undefined;
      setPane(pending.session, pending.pane);
    } else {
      unresolved = pending;
    }
  }

  async function refresh(): Promise<readonly string[] | undefined> {
    if (!namedOnly && remembered.history === true) {
      const history = await calls.call({ kind: 'list_session_history', thread });
      if (!current) return undefined;
      if (history.kind === 'session_history') {
        withHistory = true;
        sessions = history.running;
        completed = history.completed;
        return [...history.running, ...history.completed];
      }
    }
    const result = await calls.call({ kind: 'list_sessions', thread });
    if (!current) return undefined;
    if (result.kind !== 'sessions') {
      if (namedOnly) problem = result.kind === 'refused' ? result.words : 'This repository’s terminal sessions are unavailable.';
      return undefined;
    }
    withHistory = false;
    completed = [];
    sessions = result.sessions;
    return result.sessions;
  }

  async function choose(session: string | undefined): Promise<void> {
    if (session !== undefined && session === split) return;
    choicesMade += 1;
    setPane(session, 'chosen');
    await tick();
    if (current && session !== undefined && chosen === session) drawer?.open();
  }

  function setPane(session: string | undefined, pane: PendingTerminal['pane']): void {
    remembered[pane] = session;
    if (pane === 'split') split = session;
    else chosen = session;
  }

  async function showSplit(session: string): Promise<void> {
    if (session === chosen) return;
    setPane(session, 'split');
    await tick();
    if (current && session === split) splitDrawer?.open();
  }

  async function hideSplit(): Promise<void> {
    setPane(undefined, 'split');
    await tick();
    if (current) splitButton?.focus();
  }

  async function openNamed(pane: PendingTerminal['pane']): Promise<void> {
    if (creating || sessions === undefined) return;
    creating = true;
    problem = undefined;
    const pending = unresolved ?? { session: crypto.randomUUID(), pane };
    remembered.unresolved = pending;
    const reply = await calls.call({ kind: 'session', thread, session: pending.session, command: { kind: 'open', rows: 24, cols: 80 } });
    if (!current) return;
    await completeOpen(pending, reply);
    if (current) creating = false;
  }

  async function completeOpen(pending: PendingTerminal, reply: TerminalReply): Promise<void> {
    const { session, pane } = pending;
    if (reply.kind === 'ready') {
      sessions = [...new Set([...(sessions ?? []), session])];
    } else if (reply.kind === 'refused' && reply.delivery === 'unknown') {
      unresolved = pending;
      const actual = await refresh();
      if (!current) return;
      if (actual?.includes(session) !== true) {
        problem = 'The runner did not confirm whether the terminal opened.';
        return;
      }
    } else {
      unresolved = undefined;
      remembered.unresolved = undefined;
      problem = reply.kind === 'refused' ? reply.words : 'The runner did not confirm the new terminal.';
      return;
    }
    unresolved = undefined;
    remembered.unresolved = undefined;
    if (pane === 'split') await showSplit(session);
    else await choose(session);
  }

  async function openSplit(): Promise<void> {
    const existing = sessions?.find((session) => session !== chosen);
    if (existing === undefined) await openNamed('split');
    else await showSplit(existing);
  }

  function closed(session: string): void {
    sessions = sessions?.filter((each) => each !== session);
    completed = completed.filter((each) => each !== session);
    if (chosen === session) void choose(undefined);
    if (split === session) void hideSplit();
  }
</script>

<div class="workspace-terminal">
  {#if sessions !== undefined}
    <div class="sessions">
      <div class="session-choice">
        <label for={fieldId}>Terminal session</label>
        <select id={fieldId} value={chosen ?? ''} disabled={creating} data-own-keys onchange={(event) => void choose(event.currentTarget.value || undefined)}>
          <option value="">{namedOnly ? 'Choose a terminal session' : 'Default terminal'}</option>
          {#each sessions.filter((session) => session !== split) as session (session)}<option value={session}>Terminal {session.slice(-8)}</option>{/each}
          {#each completed.filter((session) => session !== split) as session (session)}<option value={session}>Script output {session.slice(-8)}</option>{/each}
        </select>
      </div>
      {#if unresolved !== undefined}
        <button type="button" disabled={creating} onclick={() => void openNamed(unresolved?.pane ?? 'chosen')}>Retry new terminal</button>
      {:else}
        <button type="button" disabled={creating || sessions.length >= LIVE_TERMINAL_LIMIT} onclick={() => void openNamed('chosen')}>New terminal</button>
      {/if}
      {#if split === undefined}
        <button type="button" bind:this={splitButton} disabled={creating || unresolved !== undefined || (namedOnly && chosen === undefined)} onclick={() => void openSplit()}>Split terminal</button>
      {:else}
        <div class="session-choice">
          <label for={`${fieldId}-split`}>Split session</label>
          <select id={`${fieldId}-split`} value={split} disabled={creating} data-own-keys onchange={(event) => void showSplit(event.currentTarget.value)}>
            {#each sessions.filter((session) => session !== chosen) as session (session)}<option value={session}>Terminal {session.slice(-8)}</option>{/each}
            {#each completed.filter((session) => session !== chosen) as session (session)}<option value={session}>Script output {session.slice(-8)}</option>{/each}
          </select>
        </div>
        <button type="button" disabled={creating} onclick={() => void hideSplit()}>Hide split</button>
      {/if}
      {#if creating}<span role="status">Opening terminal…</span>{/if}
    </div>
  {/if}
  {#if problem !== undefined}<p class="session-problem" role="alert">{problem}</p>{/if}
  <div class="terminal-panes" class:split={split !== undefined}>
    {#if !namedOnly || chosen !== undefined}
      {#key chosen}
        <LocalTerminalDrawer bind:this={drawer} {thread} {worktree} {calls} {onContext} {sideDraft} {onPreview} {withHistory} scriptReceipt={chosen !== undefined && (chosen === requestedSession || completed.includes(chosen))} session={chosen} onSessionClosed={closed} />
      {/key}
    {/if}
    {#if split !== undefined}
      {#key split}
        <div class="split-pane">
          <LocalTerminalDrawer bind:this={splitDrawer} {thread} {worktree} {calls} {onContext} {sideDraft} {onPreview} {withHistory} scriptReceipt={completed.includes(split)} session={split} onSessionClosed={closed} area="Split worktree terminal" heading="Split terminal" />
        </div>
      {/key}
    {/if}
  </div>
</div>

<style>
  .workspace-terminal {
    display: flex;
    flex-direction: column;
    block-size: 100%;
    min-block-size: 0;
    background: var(--surface-base);
    color: var(--text);
    font-size: var(--code-text-meta);
    container-type: inline-size;
  }

  .terminal-panes {
    flex: 1;
    min-block-size: 0;
    overflow: auto;
  }

  .terminal-panes.split {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    grid-template-rows: minmax(7rem, 1fr);
  }

  .split-pane {
    min-inline-size: 0;
    min-block-size: 0;
    border-inline-start: var(--border-thin) solid var(--border-subtle);
  }

  @container (max-width: 36rem) {
    .terminal-panes.split {
      grid-template-columns: minmax(0, 1fr);
      grid-template-rows: repeat(2, minmax(7rem, 1fr));
    }

    .split-pane {
      border-inline-start: 0;
      border-block-start: var(--border-thin) solid var(--border-subtle);
    }
  }

  .sessions {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: var(--space-2);
    padding: var(--space-1) var(--space-3);
    border-block-end: var(--border-thin) solid var(--code-line);
  }

  .session-choice {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    min-inline-size: 0;
  }

  select, button {
    min-block-size: var(--control-sm);
    max-inline-size: 100%;
    padding-inline: var(--space-2);
    border: var(--border-thin) solid var(--border-subtle);
    border-radius: var(--radius-md);
    background: var(--surface-raised);
    color: inherit;
    font: inherit;
  }

  select:focus-visible, button:focus-visible {
    outline: var(--border-focus) solid var(--focus-ring);
  }

  button:disabled { opacity: var(--opacity-disabled); }
  .session-problem { color: var(--status-down-text); }
</style>
